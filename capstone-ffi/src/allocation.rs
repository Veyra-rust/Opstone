//! Own C-visible allocations and dispatch installed C hooks process-wide.
//! Decoder and formatter internals continue using Rust allocation.
use super::{
    bindings::{cs_detail, cs_insn},
    lock, Engine,
};
use std::{
    alloc::{alloc, alloc_zeroed, dealloc, realloc, Layout},
    collections::HashMap,
    ffi::{c_char, c_int, c_void, VaList},
    ptr,
    sync::{LazyLock, Mutex},
};

#[path = "allocation_private.rs"]
mod private;
pub(super) use private::{bpf_input, module, Tables};

type Alloc = unsafe extern "C" fn(usize) -> *mut c_void;
type Calloc = unsafe extern "C" fn(usize, usize) -> *mut c_void;
type Realloc = unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void;
type Free = unsafe extern "C" fn(*mut c_void);
pub(super) type Vsnprintf =
    unsafe extern "C" fn(*mut c_char, usize, *const c_char, VaList<'_>) -> c_int;

pub(super) unsafe extern "C" fn call_format(
    callback: Vsnprintf,
    dst: *mut c_char,
    size: usize,
    format: *const c_char,
    args: ...
) -> c_int {
    unsafe { callback(dst, size, format, args) }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Hooks {
    malloc: Option<Alloc>,
    calloc: Option<Calloc>,
    realloc: Option<Realloc>,
    free: Option<Free>,
    vsnprintf: Option<Vsnprintf>,
}
static HOOKS: Mutex<Option<Hooks>> = Mutex::new(None);
pub(super) unsafe fn setup(value: usize) -> u32 {
    let Some(h) = (value as *const Hooks).as_ref() else {
        return super::OPTION;
    };
    *lock(&HOOKS) = Some(*h);
    super::OK
}
#[derive(Clone, Copy)]
enum Request {
    Handle,
    RowArray,
    Uninitialized,
}
#[derive(Clone, Copy)]
pub(super) struct Heap(Option<Hooks>);
impl Heap {
    // The public API installs a complete allocator before opening handles.
    // A replacement table can wrap the same allocator with different hooks.
    fn hooks(self) -> Option<Hooks> {
        self.0.and_then(|_| *lock(&HOOKS))
    }

    /// Copy a stable printer string into its application-owned temporary buffer.
    pub(super) fn printer_string(
        self,
        bytes: &[u8],
        size: usize,
        terminator: usize,
    ) -> Option<Block> {
        if bytes.len() >= size || terminator > bytes.len() {
            return None;
        }
        let block = self.block::<u8>(size, Request::Uninitialized)?;
        unsafe {
            let p = block.address as *mut u8;
            p.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
            p.add(bytes.len()).write(0);
            p.add(terminator).write(0);
        }
        Some(block)
    }
    pub(super) fn formatter(self) -> Option<Vsnprintf> {
        self.hooks().and_then(|h| h.vsnprintf)
    }
    pub(super) fn format_skipdata(self, output: &mut [c_char], bytes: &[u8]) {
        let mut pos = 0;
        for (index, &byte) in bytes.iter().enumerate() {
            let dst = &mut output[pos..];
            let Some(capacity) = dst.len().checked_sub(1) else {
                break;
            };
            if let Some(callback) = self.formatter() {
                let format = if index == 0 { c"0x%02x" } else { c", 0x%02x" };
                // uint8_t promotes to int at the C variadic boundary.
                let written = unsafe {
                    call_format(
                        callback,
                        dst.as_mut_ptr(),
                        dst.len(),
                        format.as_ptr(),
                        i32::from(byte),
                    )
                };
                let Ok(n) = usize::try_from(written) else {
                    dst[0] = 0;
                    break;
                };
                if n > capacity {
                    dst[capacity] = 0;
                    break;
                }
                pos += n;
            } else {
                let hex = b"0123456789abcdef";
                let piece = [
                    b',',
                    b' ',
                    b'0',
                    b'x',
                    hex[(byte >> 4) as usize],
                    hex[(byte & 15) as usize],
                ];
                let chars = if index == 0 { &piece[2..] } else { &piece[..] };
                let n = chars.len().min(capacity);
                for (dest, c) in dst.iter_mut().zip(&chars[..n]) {
                    *dest = *c as c_char;
                }
                dst[n] = 0;
                if n < chars.len() {
                    break;
                }
                pos += n;
            }
        }
    }
    pub(super) fn current() -> Result<Self, u32> {
        let hooks = *lock(&HOOKS);
        if hooks.is_some_and(|h| {
            h.malloc.is_none()
                || h.calloc.is_none()
                || h.realloc.is_none()
                || h.free.is_none()
                || h.vsnprintf.is_none()
        }) {
            return Err(8);
        }
        Ok(Self(hooks))
    }
    fn block<T>(&self, count: usize, method: Request) -> Option<Block> {
        let layout = Layout::array::<T>(count).ok()?;
        if layout.size() == 0 {
            return None;
        }
        // The installed callbacks implement malloc/calloc's size and alignment contract.
        let hooks = self.hooks();
        let p = unsafe {
            match (hooks, method) {
                (Some(h), Request::Handle) => (h.calloc?)(count, size_of::<T>()).cast(),
                (Some(h), Request::RowArray) => (h.calloc?)(size_of::<T>(), count).cast(),
                (Some(h), Request::Uninitialized) => (h.malloc?)(layout.size()).cast(),
                (None, Request::Uninitialized) => alloc(layout),
                (None, _) => alloc_zeroed(layout),
            }
        };
        if p.is_null() {
            return None;
        }
        Some(Block {
            address: p as usize,
            layout,
            free: hooks.and_then(|h| h.free),
        })
    }
    fn resize(&self, block: &mut Block, count: usize) -> Option<()> {
        let layout = Layout::array::<cs_insn>(count).ok()?;
        let p = unsafe {
            match self.hooks() {
                Some(h) => (h.realloc?)(block.address as *mut c_void, layout.size()).cast(),
                None => realloc(block.address as *mut u8, block.layout, layout.size()),
            }
        };
        if p.is_null() {
            return None;
        }
        block.address = p as usize;
        block.layout = layout;
        Some(())
    }
    pub(super) fn option_block<T>(&self) -> Option<Block> {
        self.block::<T>(1, Request::Uninitialized)
    }
    pub(super) fn handle(&self) -> Option<Block> {
        if self.0.is_some() {
            self.block::<private::Handle>(1, Request::Handle)
        } else {
            self.block::<usize>(1, Request::Handle)
        }
    }
}

pub(super) struct Block {
    pub(super) address: usize,
    layout: Layout,
    free: Option<Free>,
}
fn active_free(original: Option<Free>) -> Option<Free> {
    original.map(|fallback| lock(&HOOKS).and_then(|h| h.free).unwrap_or(fallback))
}
impl Drop for Block {
    fn drop(&mut self) {
        // The block is uniquely owned. The C API requires clients to release
        // it via cs_free or cs_close and keeps the associated callback alive.
        unsafe {
            match active_free(self.free) {
                Some(f) => f(self.address as *mut c_void),
                None => dealloc(self.address as *mut u8, self.layout),
            }
        }
    }
}

struct Allocation {
    // Release operand detail in instruction order before releasing the array.
    details: Vec<Option<Block>>,
    slots: Block,
}
static BLOCKS: LazyLock<Mutex<HashMap<usize, Allocation>>> = LazyLock::new(Default::default);
type Row = (cs_insn, Option<Box<cs_detail>>);
impl Allocation {
    fn append(&mut self, storage: Option<Block>, (mut row, detail): Row) -> Option<()> {
        self.details.try_reserve(1).ok()?;
        let block = if let Some(value) = detail {
            let block = storage?;
            row.detail = block.address as *mut cs_detail;
            unsafe {
                row.detail.write(*value);
            }
            Some(block)
        } else {
            row.detail = ptr::null_mut();
            None
        };
        // The caller reserves slots before appending. The block can move only
        // between writes, before any pointer into it has been published.
        unsafe {
            (self.slots.address as *mut cs_insn)
                .add(self.details.len())
                .write(row);
        }
        self.details.push(block);
        Some(())
    }
    fn release_details(&mut self) {
        for slot in &mut self.details {
            if slot.is_some() {
                drop(slot.take());
            } else if let Some(free) = active_free(self.slots.free) {
                unsafe { free(ptr::null_mut()) };
            }
        }
    }

    fn resize(&mut self, heap: Heap, count: usize, has_detail: bool) -> Option<()> {
        let result = heap.resize(&mut self.slots, count);
        if result.is_none() && has_detail {
            // The cleanup loop visits every retained row, including skipdata
            // records whose detail buffer was already freed during decoding.
            self.release_details();
        }
        result
    }

    fn publish(self) -> *mut cs_insn {
        let p = self.slots.address;
        lock(&BLOCKS).insert(p, self);
        p as *mut cs_insn
    }
}

pub(super) fn allocate_slot(engine: &Engine, row: Row) -> *mut cs_insn {
    let result = (|| {
        let mut block = Allocation {
            slots: engine.heap.block::<cs_insn>(1, Request::Uninitialized)?,
            details: Vec::new(),
        };
        let detail = if row.1.is_some() {
            Some(engine.heap.block::<cs_detail>(1, Request::Uninitialized)?)
        } else {
            None
        };
        block.append(detail, row)?;
        Some(block.publish())
    })();
    result.unwrap_or_else(|| {
        engine.err.store(1, std::sync::atomic::Ordering::Relaxed);
        ptr::null_mut()
    })
}

pub(super) fn allocate_bulk(
    engine: &Engine,
    count: usize,
    has_detail: bool,
    size: usize,
    mut decode: impl FnMut(
        usize,
        &mut Option<Block>,
    ) -> Option<(cs_insn, Option<Box<cs_detail>>, usize)>,
) -> Option<(usize, *mut cs_insn)> {
    // Upstream starts with 32 records unless the client requests fewer.
    let mut chunk = if count == 0 { 32 } else { count.min(32) };
    let mut capacity = chunk;
    let Some(slots) = engine.heap.block::<cs_insn>(capacity, Request::RowArray) else {
        engine.err.store(1, std::sync::atomic::Ordering::Relaxed);
        // cs_disasm preserves the caller's output pointer on its first calloc failure.
        return None;
    };
    let result = (|| {
        let mut block = Allocation {
            slots,
            details: Vec::new(),
        };
        let mut offset = 0;
        while offset < size {
            let mut storage = if has_detail {
                Some(engine.heap.block::<cs_detail>(1, Request::Uninitialized)?)
            } else {
                None
            };
            let Some((row, detail, advance)) = decode(offset, &mut storage) else {
                break;
            };
            block.append(storage, (row, detail))?;
            offset += advance;
            let n = block.details.len();
            if n == count {
                break;
            }
            if n == capacity {
                chunk = chunk.checked_mul(8)? / 5;
                capacity = capacity.checked_add(chunk)?;
                block.resize(engine.heap, capacity, has_detail)?;
            }
        }
        let n = block.details.len();
        if n == 0 {
            return Some((0, ptr::null_mut()));
        }
        if n != capacity {
            block.resize(engine.heap, n, has_detail)?;
        }
        Some((n, block.publish()))
    })();
    Some(result.unwrap_or_else(|| {
        engine.err.store(1, std::sync::atomic::Ordering::Relaxed);
        (0, ptr::null_mut())
    }))
}
pub(super) fn release(p: *mut cs_insn) {
    let owner = lock(&BLOCKS).remove(&(p as usize));
    if let Some(mut owner) = owner {
        owner.release_details();
    } else if p.is_null() {
        let free = lock(&HOOKS).and_then(|h| h.free);
        if let Some(free) = free {
            unsafe { free(ptr::null_mut()) }
        }
    }
}
/// Fill a caller-supplied iterator record. The caller retains ownership of
/// the slot and its attached detail buffer for the duration of the call.
pub(super) unsafe fn replace(
    slot: *mut cs_insn,
    row: cs_insn,
    detail: Option<Box<cs_detail>>,
    arch: u32,
) -> bool {
    if let Some(mut detail) = detail {
        let dst = unsafe { ptr::addr_of!((*slot).detail).read() };
        if dst.is_null() {
            return false;
        }
        if arch == 4 {
            unsafe { crate::powerpc::post_iter(row.id, &mut detail, &(*slot).mnemonic) };
        }
        unsafe { dst.write(*detail) };
    }
    // cs_insn::detail is last. Preserve it even when details are disabled
    // and the caller has supplied storage without initializing that field.
    unsafe {
        ptr::copy_nonoverlapping(
            ptr::from_ref(&row).cast::<u8>(),
            slot.cast::<u8>(),
            std::mem::offset_of!(cs_insn, detail),
        );
    }
    true
}
