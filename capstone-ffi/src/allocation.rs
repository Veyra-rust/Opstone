//! Own C-visible allocations with the allocator selected when each was created.
//! Decoder and formatter internals continue using Rust allocation.
use super::{
    bindings::{cs_detail, cs_insn},
    lock, Engine,
};
use std::{
    alloc::{alloc, alloc_zeroed, dealloc, Layout},
    collections::HashMap,
    ffi::c_void,
    ptr,
    sync::{LazyLock, Mutex},
};

type Alloc = unsafe extern "C" fn(usize) -> *mut c_void;
type Calloc = unsafe extern "C" fn(usize, usize) -> *mut c_void;
type Realloc = unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void;
type Free = unsafe extern "C" fn(*mut c_void);

#[repr(C)]
#[derive(Clone, Copy)]
struct Hooks {
    malloc: Option<Alloc>,
    calloc: Option<Calloc>,
    realloc: Option<Realloc>,
    free: Option<Free>,
    // va_list is platform-specific. Save presence only, and render using Rust.
    vsnprintf: Option<unsafe extern "C" fn()>,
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
pub(super) struct Heap(Option<Hooks>);
impl Heap {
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
    fn block<T>(&self, count: usize, zero: bool) -> Option<Block> {
        let layout = Layout::array::<T>(count).ok()?;
        if layout.size() == 0 {
            return None;
        }
        // The installed callbacks implement malloc/calloc's size and alignment contract.
        let p = unsafe {
            match self.0 {
                Some(h) if zero => (h.calloc?)(count, std::mem::size_of::<T>()).cast(),
                Some(h) => (h.malloc?)(layout.size()).cast(),
                None if zero => alloc_zeroed(layout),
                None => alloc(layout),
            }
        };
        if p.is_null() {
            return None;
        }
        Some(Block {
            address: p as usize,
            layout,
            free: self.0.and_then(|h| h.free),
        })
    }
    pub(super) fn handle(&self) -> Option<Block> {
        self.block::<usize>(1, true)
    }
}

pub(super) struct Block {
    pub(super) address: usize,
    layout: Layout,
    free: Option<Free>,
}
impl Drop for Block {
    fn drop(&mut self) {
        // The block is uniquely owned. The C API requires clients to release
        // it via cs_free or cs_close and keeps the associated callback alive.
        unsafe {
            match self.free {
                Some(f) => f(self.address as *mut c_void),
                None => dealloc(self.address as *mut u8, self.layout),
            }
        }
    }
}

struct Allocation {
    _slots: Block,
    details: Vec<Option<Block>>,
}
static BLOCKS: LazyLock<Mutex<HashMap<usize, Allocation>>> = LazyLock::new(Default::default);
pub(super) fn allocate(
    engine: &Engine,
    records: Vec<(cs_insn, Option<Box<cs_detail>>)>,
) -> *mut cs_insn {
    let result = (|| {
        let slots = engine.heap.block::<cs_insn>(records.len(), false)?;
        let pointer = slots.address as *mut cs_insn;
        let mut details = Vec::with_capacity(records.len());
        for (n, (mut slot, detail)) in records.into_iter().enumerate() {
            let block = if let Some(value) = detail {
                let block = engine.heap.block::<cs_detail>(1, false)?;
                slot.detail = block.address as *mut cs_detail;
                unsafe {
                    slot.detail.write(*value);
                }
                Some(block)
            } else {
                slot.detail = ptr::null_mut();
                None
            };
            unsafe {
                pointer.add(n).write(slot);
            }
            details.push(block);
        }
        lock(&BLOCKS).insert(
            slots.address,
            Allocation {
                _slots: slots,
                details,
            },
        );
        Some(pointer)
    })();
    result.unwrap_or_else(|| {
        engine.err.store(1, std::sync::atomic::Ordering::Relaxed);
        ptr::null_mut()
    })
}
pub(super) fn release(p: *mut cs_insn) {
    let owner = lock(&BLOCKS).remove(&(p as usize));
    drop(owner);
}
pub(super) fn replace(
    slot: *mut cs_insn,
    mut row: cs_insn,
    detail: Option<Box<cs_detail>>,
) -> bool {
    let allocations = lock(&BLOCKS);
    let Some(a) = allocations.get(&(slot as usize)) else {
        return false;
    };
    let Some(stored) = a.details.first() else {
        return false;
    };
    match (stored, detail) {
        (Some(b), value) => {
            row.detail = b.address as *mut cs_detail;
            if let Some(d) = value {
                unsafe {
                    row.detail.write(*d);
                }
            }
        }
        (None, Some(_)) => return false,
        (None, None) => row.detail = ptr::null_mut(),
    }
    unsafe {
        slot.write(row);
    }
    true
}
