//! Allocation layouts visible to a custom 5.0.9 allocator. Rust owns its
//! native decoder tables; only a registered C allocator needs these blocks.
use super::{Block, Free, Heap, Request};
use crate::bindings::{cs_m680x, cs_m68k, cs_sh};
use std::{ptr, sync::OnceLock};

// cs_priv.h, MCRegisterInfo.h and the architecture disassembler headers.
// Keep pointers pointer-sized so the 32-bit and Windows layouts follow C.
#[repr(C)]
pub(super) struct Handle {
    arch_mode: [u32; 2],
    backend: [usize; 9],
    errnum: u32,
    it_states: [u8; 8],
    it_size: u32,
    options: [u32; 3],
    printing: [bool; 2],
    caches_and_names: [usize; 4],
    x86_max: u32,
    skipdata: bool,
    skip_width: u8,
    skipdata_setup: [usize; 3],
    regsize_access_names: [usize; 3],
}
#[repr(C)]
struct RegisterInfo {
    descriptor: usize,
    registers: [u32; 3],
    classes: usize,
    counts: [u32; 2],
    tables: [usize; 4],
    subreg_indices: u32,
    encodings: usize,
}
#[repr(C)]
struct M68k {
    code: usize,
    len: usize,
    base: u64,
    instruction: usize,
    registers: [u32; 4],
    detail: cs_m68k,
    reads: [u16; 20],
    nread: u8,
    writes: [u16; 20],
    nwritten: u8,
    groups: [u8; 8],
    ngroups: u8,
}
#[repr(C)]
struct M680x {
    code: usize,
    size: u32,
    offset: u16,
    cpu_type: u32,
    detail: cs_m680x,
    cpu: usize,
    insn: u32,
    insn_size: u8,
}
#[repr(C)]
struct Mos {
    prefix: usize,
    options: [u32; 3],
}

#[repr(C)]
struct BpfInstruction {
    opcode: u16,
    immediate: u64,
    registers_offsets: [u8; 4],
    offset: u16,
    size: u8,
}
/// The BPF reader creates one temporary for every input of at least 8 bytes,
/// including encodings it later rejects.
pub(crate) fn bpf_input(heap: Heap, arch: u32, len: usize) -> Result<Option<Block>, ()> {
    if arch != 14 || len < 8 || heap.0.is_none() {
        return Ok(None);
    }
    heap.block::<BpfInstruction>(1, Request::Uninitialized)
        .map(Some)
        .ok_or(())
}
pub(crate) struct Tables {
    slots: [Option<Block>; 3],
    mapping: OnceLock<Block>,
    free: Free,
}
impl Tables {
    pub(crate) fn map(&self, heap: Heap, arch: u32) {
        if self.mapping.get().is_some() {
            return;
        }
        // Mapping.c allocates max internal mapped ID + 1 unsigned shorts.
        let entries = match arch {
            0 => 3216,
            1 => 6343,
            2 => 1785,
            4 => 2219,
            5 => 494,
            6 => 2800,
            7 => 247,
            9 => 280,
            15 => 450,
            _ => return,
        };
        if let Some(block) = heap.block::<u16>(entries, Request::Handle) {
            // Invoke the allocator without holding a lock. Concurrent callers
            // can publish just one cache and release any redundant block.
            let _ = self.mapping.set(block);
        }
    }
}
impl Drop for Tables {
    fn drop(&mut self) {
        // cs_close calls free even for an unused mapping or x86 lookup table.
        self.slots[0] = self.mapping.take();
        for slot in &mut self.slots {
            if slot.is_some() {
                drop(slot.take());
            } else {
                let free = super::active_free(Some(self.free)).unwrap_or(self.free);
                unsafe { free(ptr::null_mut()) }
            }
        }
    }
}
pub(crate) fn module(heap: Heap, arch: u32) -> Option<(Option<Block>, Option<Tables>)> {
    let Some(h) = heap.0 else {
        return Some((None, None));
    };
    let bytes = match arch {
        8 => size_of::<M68k>(),
        10 => size_of::<M680x>(),
        11 | 13 | 14 => 0,
        12 => size_of::<Mos>(),
        16 => size_of::<cs_sh>(),
        _ => size_of::<RegisterInfo>(),
    };
    let printer = if bytes != 0 {
        Some(heap.block::<u8>(bytes, Request::Uninitialized)?)
    } else {
        None
    };
    let mut slots: [Option<Block>; 3] = Default::default();
    if arch == 3 {
        // X86_build_lookup_tables sizes both arrays by the largest mapped
        // internal opcode in the stable release, plus its zero entry.
        const ENTRIES: usize = 15_289;
        slots[1] = Some(heap.block::<u16>(ENTRIES, Request::Uninitialized)?);
        slots[2] = Some(heap.block::<u32>(ENTRIES, Request::Handle)?);
    }
    Some((
        printer,
        Some(Tables {
            slots,
            mapping: OnceLock::new(),
            free: h.free?,
        }),
    ))
}
