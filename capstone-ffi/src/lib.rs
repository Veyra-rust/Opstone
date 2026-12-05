//! Capstone 5.0.9 C entry points. Callers must follow the ownership and pointer
//! contracts of the stable C header. All decoder code resides in the safe opstone crate.
#![allow(clippy::missing_safety_doc)]
mod access;
mod allocation;
#[allow(dead_code, non_camel_case_types, non_upper_case_globals)]
mod bindings;
mod bpf;
mod callback_print;
mod evm;
mod m68k;
mod m680x;
mod mips;
mod powerpc;
mod mos;
mod names;
mod options;
mod riscv;
mod sh;
mod tricore;
mod sparc;
mod systemz;
mod tms320c64x;
mod translate;
mod wasm;
mod xcore;
use bindings::*;
use opstone::StreamState;
use std::{
    collections::HashMap,
    ffi::{c_char, c_int, c_void, CStr},
    ptr, slice,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc, LazyLock, Mutex, MutexGuard,
    },
};

const OK: u32 = 0;
const ARCH: u32 = 2;
const HANDLE: u32 = 3;
const CSH: u32 = 4;
const MODE: u32 = 5;
const OPTION: u32 = 6;
const DETAIL: u32 = 7;
const SKIPDATA: u32 = 11;
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
#[derive(Clone)]
struct Config {
    arch: u32,
    mode: u32,
    syntax: usize,
    detail: bool,
    skip: bool,
    unsigned: bool,
    skip_width: usize,
    data_mnemonic: usize,
    callback: cs_skipdata_cb_t,
    user_data: usize,
}
struct Engine {
    _printer: Option<allocation::Block>,
    mnemonic: Mutex<options::Names>,
    config: Mutex<Config>,
    state: Mutex<StreamState>,
    err: AtomicU32,
    heap: allocation::Heap,
    tables: Option<allocation::Tables>,
    _handle: allocation::Block,
}
static ENGINES: LazyLock<Mutex<HashMap<usize, Arc<Engine>>>> = LazyLock::new(Default::default);
fn engine(id: usize) -> Option<Arc<Engine>> {
    lock(&ENGINES).get(&id).cloned()
}
fn empty_insn() -> cs_insn {
    unsafe { std::mem::zeroed() }
}
fn empty_detail() -> Box<cs_detail> {
    Box::new(unsafe { std::mem::zeroed() })
}
#[no_mangle]
pub unsafe extern "C" fn cs_version(major: *mut c_int, minor: *mut c_int) -> u32 {
    if !major.is_null() && !minor.is_null() {
        major.write(5);
        minor.write(0);
    }
    5 << 8
}
#[no_mangle]
pub extern "C" fn cs_support(query: c_int) -> bool {
    if query == 0xffff {
        return (0..18).all(|arch| translate::names(arch).is_some());
    }
    u32::try_from(query)
        .ok()
        .and_then(translate::names)
        .is_some()
}
#[no_mangle]
pub unsafe extern "C" fn cs_open(arch: u32, mode: u32, out: *mut usize) -> u32 {
    let Some(out) = out.as_mut() else {
        return CSH;
    };
    let heap = match allocation::Heap::current() {
        Ok(h) => h,
        Err(e) => return e,
    };
    if translate::names(arch).is_none() {
        *out = 0;
        return ARCH;
    }
    // EVM/WASM and a missing M680X CPU reject the mode in their initializer
    // after the common handle has been allocated.
    let valid = translate::valid_mode(arch, mode);
    if !valid && !(matches!(arch, 11 | 13) || arch == 10 && mode == 0) {
        *out = 0;
        return MODE;
    }
    let Some(token) = heap.handle() else {
        return 1;
    };
    if !valid {
        *out = 0;
        return MODE;
    }
    let Some((printer, tables)) = allocation::module(heap, arch) else {
        *out = 0;
        return 1;
    };
    let id = token.address;
    let config = Config {
        arch,
        mode,
        syntax: 0,
        detail: false,
        skip: false,
        unsigned: false,
        skip_width: 0,
        data_mnemonic: 0,
        callback: None,
        user_data: 0,
    };
    lock(&ENGINES).insert(
        id,
        Arc::new(Engine {
            config: Mutex::new(config),
            state: Mutex::default(),
            err: AtomicU32::new(OK),
            heap,
            _printer: printer,
            mnemonic: Mutex::default(),
            tables,
            _handle: token,
        }),
    );
    *out = id;
    OK
}
#[no_mangle]
pub unsafe extern "C" fn cs_close(handle: *mut usize) -> u32 {
    if handle.is_null() {
        return CSH;
    }
    let id = unsafe { handle.read() };
    let removed = lock(&ENGINES).remove(&id);
    let Some(engine) = removed else {
        return CSH;
    };
    drop(engine);
    unsafe { handle.write(0) };
    OK
}
#[no_mangle]
pub extern "C" fn cs_errno(handle: usize) -> u32 {
    engine(handle).map_or(CSH, |h| h.err.load(Ordering::Relaxed))
}
#[no_mangle]
pub extern "C" fn cs_strerror(code: u32) -> *const c_char {
    match code {
        0 => c"OK (CS_ERR_OK)",
        1 => c"Out of memory (CS_ERR_MEM)",
        2 => c"Invalid/unsupported architecture(CS_ERR_ARCH)",
        3 => c"Invalid handle (CS_ERR_HANDLE)",
        4 => c"Invalid csh (CS_ERR_CSH)",
        5 => c"Invalid mode (CS_ERR_MODE)",
        6 => c"Invalid option (CS_ERR_OPTION)",
        7 => c"Details are unavailable (CS_ERR_DETAIL)",
        8 => c"Dynamic memory management uninitialized (CS_ERR_MEMSETUP)",
        9 => c"Different API version between core & binding (CS_ERR_VERSION)",
        10 => c"Information irrelevant in diet engine (CS_ERR_DIET)",
        11 => c"Information irrelevant for 'data' instruction in SKIPDATA mode (CS_ERR_SKIPDATA)",
        12 => c"AT&T syntax is unavailable (CS_ERR_X86_ATT)",
        13 => c"INTEL syntax is unavailable (CS_ERR_X86_INTEL)",
        14 => c"MASM syntax is unavailable (CS_ERR_X86_MASM)",
        _ => c"Unknown error code",
    }
    .as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn cs_option(handle: usize, option: u32, value: usize) -> u32 {
    if option == 4 {
        return allocation::setup(value);
    }
    let Some(h) = engine(handle) else {
        return CSH;
    };
    if option == 7 {
        return options::rename(&h, (value as *const cs_opt_mnem).as_ref());
    }
    let mut cfg = lock(&h.config);
    // cs_mode is a 32-bit enum. The common disallowed-bit mask tests
    // that field when the option value is passed through size_t.
    let mode = value as u32;
    let result = match option {
        1 | 3 if cfg.arch == 13 => OPTION,
        1 if cfg.arch == 8 => OK,
        1 if cfg.arch == 9 => {
            cfg.syntax |= (value as u32) as usize;
            OK
        }
        1 if cfg.arch == 2 => OPTION,
        1 if cfg.arch == 4 => {
            cfg.syntax = (value as u32) as usize;
            OK
        }
        1 if cfg.arch == 5 => OK,
        1 if matches!(cfg.arch, 10 | 16) => OK,
        1 if matches!(cfg.arch, 0 | 1 | 6 | 7 | 9 | 11 | 14 | 15 | 17)
            || value == 0
            || (cfg.arch == 3 && matches!(value, 1 | 2 | 4))
            || (cfg.arch == 12 && value == 5) =>
        {
            cfg.syntax = (value as u32) as usize;
            OK
        }
        2 => {
            cfg.detail = value as u32 != 0;
            OK
        }
        // MSVC stores cs_mode as a signed enum. In cs_option, size_t
        // sign-extends each disallowed-mode mask whose bit 31 is set.
        #[cfg(all(target_env = "msvc", target_pointer_width = "64"))]
        3 if value > u32::MAX as usize && matches!(cfg.arch, 3 | 10 | 12 | 15 | 17) => OPTION,
        3 if cfg.arch == 16 && mode & !0x8000_00fe == 0 => OK,
        3 if cfg.arch == 10 && mode & !0x7fe == 0 => OK,
        3 if cfg.arch == 11 || (matches!(cfg.arch, 6 | 7) && mode & !0x8000_0000 == 0) => OK,
        3 if cfg.arch == 2 && mode & !0x8000_00fc == 0 => {
            cfg.mode = mode | if mode & 64 != 0 { 4 } else { 0 };
            OK
        }
        3 if cfg.arch == 9 && mode & !0x8000_0000 == 0 => {
            cfg.mode |= mode;
            OK
        }
        3 if cfg.arch == 8 && mode & !0x8000_007e == 0 => OK,
        3 if cfg.arch == 17 && mode & !0xfe == 0 => OK,
        3 if cfg.arch == 15 && mode & !7 == 0 => OK,
        3 if translate::valid_mode(cfg.arch, mode) => {
            cfg.mode = if cfg.arch == 12 && mode == 0 {
                // Stable MOS retains its selected CPU while clearing the long-width flags.
                if cfg.mode & 0x70 != 0 {
                    16
                } else {
                    cfg.mode
                }
            } else {
                mode
            };
            OK
        }
        3 => OPTION,
        5 => {
            cfg.skip = value == 3;
            if cfg.skip && cfg.skip_width == 0 {
                cfg.skip_width = options::skip_width(&cfg);
            }
            OK
        }
        6 => {
            if let Some(s) = (value as *const cs_opt_skipdata).as_ref() {
                cfg.data_mnemonic = s.mnemonic as usize;
                cfg.callback = s.callback;
                cfg.user_data = s.user_data as usize;
            }
            OK
        }
        8 => {
            cfg.unsigned = value as u32 != 0;
            OK
        }
        1 => OPTION,
        _ if matches!(cfg.arch, 2 | 13) => OPTION,
        _ => OK,
    };
    if option == 1 && result == OPTION && matches!(cfg.arch, 3 | 12) {
        h.err.store(OPTION, Ordering::Relaxed);
    }
    result
}
fn ctext(dst: &mut [c_char], s: &str) {
    cbytes(dst, s.as_bytes());
}
fn cbytes(dst: &mut [c_char], source: &[u8]) {
    let count = source.len().min(dst.len().saturating_sub(1));
    for (d, &byte) in dst.iter_mut().zip(&source[..count]) {
        *d = byte as c_char;
    }
    if let Some(end) = dst.get_mut(count) {
        *end = 0;
    }
}
unsafe fn bytes<'a>(p: *const u8, size: usize) -> Option<&'a [u8]> {
    if size == 0 {
        return Some(&[]);
    }
    if p.is_null() || size > isize::MAX as usize {
        return None;
    }
    Some(slice::from_raw_parts(p, size))
}
fn next(
    cfg: &Config,
    h: &Engine,
    code: &[u8],
    offset: usize,
    pc: u64,
    iterator: bool,
    release_failed_detail: impl FnOnce(),
) -> Option<(cs_insn, Option<Box<cs_detail>>, usize)> {
    let remaining = code.get(offset..)?;
    if remaining.is_empty() {
        return None;
    }
    let heap = h.heap;
    let rec = allocation::bpf_input(heap, cfg.arch, remaining.len())
        .ok()
        .and_then(|_scratch| {
            let mut state = lock(&h.state);
            if cfg.arch == 0 {
                state.continue_capstone5_at(pc);
            }
            translate::decode(cfg, remaining, pc, &mut state)
        });
    let mut slot = empty_insn();
    slot.address = pc;
    let (n, extra, skipped) = if let Some(mut rec) = rec {
        if cfg.arch != 0 {
            if let Some(tables) = &h.tables {
                tables.map(heap, cfg.arch);
            }
        }
        slot.id = rec.id;
        if !heap
            .formatter()
            .is_some_and(|cb| callback_print::render(cb, h, cfg, &mut rec, remaining, &mut slot))
        {
            ctext(&mut slot.mnemonic, &rec.mnemonic);
            ctext(&mut slot.op_str, &rec.args);
        }
        // The application's formatter can change this list while printing.
        // fill_insn applies mnemonic overrides to the mapped x86 opcode.
        // cs_disasm and cs_disasm_iter apply the predicate ID adjustment later.
        const X86_INS_VCMP: u32 = 797;
        let mnemonic_id = if cfg.arch == 3 && rec.id != X86_INS_VCMP {
            rec.id - unsafe { rec.detail.__bindgen_anon_1.x86.avx_cc }
        } else {
            rec.id
        };
        let name = lock(&h.mnemonic).get(&mnemonic_id).cloned();
        if let Some(name) = name {
            let table = if cfg.arch == 14 && cfg.mode & 1 != 0 {
                Some(&translate::BPF_EXTENDED)
            } else {
                translate::names(cfg.arch)
            };
            if let Some(canonical) = table.and_then(|t| t.lookup('i', mnemonic_id)) {
                name.apply(canonical, &mut slot.mnemonic);
            }
        }
        // 5.0.9 cs_disasm_iter adds the comparison predicate after fill_insn.
        // The bulk entry point explicitly exempts X86_INS_VCMP.
        if iterator && cfg.arch == 3 && slot.id == X86_INS_VCMP {
            slot.id += unsafe { rec.detail.__bindgen_anon_1.x86.avx_cc };
        }
        let extra = cfg.detail.then(|| Box::new(rec.detail));
        (rec.size, extra, false)
    } else {
        release_failed_detail();
        let minimum = cfg.skip_width;
        if !cfg.skip || remaining.len() < minimum {
            return None;
        }
        // The caller-provided callback follows the lifetime of the C buffer and
        // executes outside the handle and allocation locks.
        let n = cfg.callback.map_or(minimum, |cb| unsafe {
            cb(
                code.as_ptr(),
                code.len(),
                offset,
                cfg.user_data as *mut c_void,
            )
        });
        if n == 0 || n > remaining.len() {
            return None;
        }
        // cs_opt_skipdata retains the caller's mnemonic pointer.
        let name = if cfg.data_mnemonic == 0 {
            c".byte"
        } else {
            unsafe { CStr::from_ptr(cfg.data_mnemonic as *const c_char) }
        };
        cbytes(&mut slot.mnemonic, name.to_bytes());
        heap.format_skipdata(&mut slot.op_str, &remaining[..n]);
        (n, None, true)
    };
    if n == 0 || n > remaining.len() {
        return None;
    }
    let copy = n.min(slot.bytes.len());
    let start = if skipped { 0 } else { n - copy };
    slot.size = copy as u16;
    slot.bytes[..copy].copy_from_slice(&remaining[start..start + copy]);
    Some((slot, extra, n))
}
#[no_mangle]
pub unsafe extern "C" fn cs_disasm(
    handle: usize,
    code: *const u8,
    size: usize,
    address: u64,
    count: usize,
    out: *mut *mut cs_insn,
) -> usize {
    let Some(out) = out.as_mut() else {
        return 0;
    };
    let Some(h) = engine(handle) else {
        return 0;
    };
    h.err.store(OK, Ordering::Relaxed);
    let Some(code) = bytes(code, size) else {
        return 0;
    };
    let cfg = lock(&h.config).clone();
    if cfg.arch == 0 {
        *lock(&h.state) = StreamState::default();
    }
    let result = allocation::allocate_bulk(&h, count, cfg.detail, code.len(), |offset, storage| {
        next(
            &cfg,
            &h,
            code,
            offset,
            address.wrapping_add(offset as u64),
            false,
            || drop(storage.take()),
        )
    });
    let Some((n, rows)) = result else { return 0 };
    *out = rows;
    n
}
#[no_mangle]
pub extern "C" fn cs_malloc(handle: usize) -> *mut cs_insn {
    let Some(h) = engine(handle) else {
        return ptr::null_mut();
    };
    let extra = lock(&h.config).detail.then(empty_detail);
    allocation::allocate_slot(&h, (empty_insn(), extra))
}
#[no_mangle]
pub unsafe extern "C" fn cs_free(p: *mut cs_insn, _count: usize) {
    allocation::release(p);
}
#[no_mangle]
pub unsafe extern "C" fn cs_disasm_iter(
    handle: usize,
    code: *mut *const u8,
    size: *mut usize,
    address: *mut u64,
    slot: *mut cs_insn,
) -> bool {
    let (Some(code), Some(size), Some(address)) = (code.as_mut(), size.as_mut(), address.as_mut())
    else {
        return false;
    };
    let Some(h) = engine(handle) else {
        return false;
    };
    if *size == 0 {
        return false;
    }
    let cfg = lock(&h.config).clone();
    h.err.store(OK, Ordering::Relaxed);
    let Some(data) = bytes(*code, *size) else {
        return false;
    };
    if slot.is_null() {
        return false;
    }
    ptr::addr_of_mut!((*slot).address).write(*address);
    let Some((r, e, advance)) = next(&cfg, &h, data, 0, *address, true, || {}) else {
        return false;
    };
    if !allocation::replace(slot, r, e, cfg.arch) {
        return false;
    }
    *code = (*code).add(advance);
    *size -= advance;
    *address = address.wrapping_add(advance as u64);
    true
}
fn name(handle: usize, id: u32, kind: char) -> *const c_char {
    engine(handle)
        .and_then(|h| {
            let cfg = lock(&h.config);
            if cfg.arch == 0 && kind == 'r' && cfg.syntax == 3 && (75..=78).contains(&id) {
                return Some([c"r9", c"r10", c"r11", c"r12"][(id - 75) as usize]);
            }
            if cfg.arch == 3 && kind == 'r' && id == 25 {
                return Some(if cfg.mode & 4 != 0 {
                    c"eflags"
                } else if cfg.mode & 8 != 0 {
                    c"rflags"
                } else {
                    c"flags"
                });
            }
            if cfg.arch == 14 && cfg.mode & 1 != 0 {
                return translate::BPF_EXTENDED.lookup(kind, id);
            }
            translate::names(cfg.arch)?.lookup(kind, id)
        })
        .map_or(ptr::null(), CStr::as_ptr)
}
#[no_mangle]
pub extern "C" fn cs_reg_name(h: usize, r: u32) -> *const c_char {
    name(h, r, 'r')
}
#[no_mangle]
pub extern "C" fn cs_insn_name(h: usize, r: u32) -> *const c_char {
    name(h, r, 'i')
}
#[no_mangle]
pub extern "C" fn cs_group_name(h: usize, r: u32) -> *const c_char {
    name(h, r, 'g')
}
unsafe fn info<T>(
    h: usize,
    insn: *const cs_insn,
    op: impl FnOnce(u32, &cs_detail) -> T,
) -> Result<T, u32> {
    let Some(engine) = engine(h) else {
        return Err(HANDLE);
    };
    let cfg = lock(&engine.config);
    let err = if !cfg.detail {
        DETAIL
    } else if let Some(i) = insn.as_ref() {
        if i.id == 0 {
            SKIPDATA
        } else if let Some(x) = i.detail.as_ref() {
            return Ok(op(cfg.arch, x));
        } else {
            DETAIL
        }
    } else {
        DETAIL
    };
    engine.err.store(err, Ordering::Relaxed);
    Err(err)
}
#[no_mangle]
pub unsafe extern "C" fn cs_insn_group(h: usize, p: *const cs_insn, v: u32) -> bool {
    info(h, p, |_, x| {
        x.groups
            .iter()
            .take(x.groups_count as usize)
            .any(|&g| u32::from(g) == v)
    })
    .unwrap_or(false)
}
#[no_mangle]
pub unsafe extern "C" fn cs_reg_read(h: usize, p: *const cs_insn, v: u32) -> bool {
    info(h, p, |_, x| {
        x.regs_read
            .iter()
            .take(x.regs_read_count as usize)
            .any(|&r| u32::from(r) == v)
    })
    .unwrap_or(false)
}
#[no_mangle]
pub unsafe extern "C" fn cs_reg_write(h: usize, p: *const cs_insn, v: u32) -> bool {
    info(h, p, |_, x| {
        x.regs_write
            .iter()
            .take(x.regs_write_count as usize)
            .any(|&r| u32::from(r) == v)
    })
    .unwrap_or(false)
}
#[no_mangle]
pub unsafe extern "C" fn cs_regs_access(
    h: usize,
    p: *const cs_insn,
    read: *mut u16,
    nread: *mut u8,
    written: *mut u16,
    nwritten: *mut u8,
) -> u32 {
    if h == 0 {
        return u32::MAX;
    }
    if read.is_null() || written.is_null() || nread.is_null() || nwritten.is_null() {
        return DETAIL;
    }
    info(h, p, |arch, d| {
        if !matches!(arch, 0 | 1 | 3 | 10 | 14 | 16 | 17) {
            if let Some(engine) = engine(h) {
                engine.err.store(ARCH, Ordering::Relaxed);
            }
            return ARCH;
        }
        let (reads, writes) = access::registers(arch, d);
        ptr::copy_nonoverlapping(reads.as_ptr(), read, reads.len());
        ptr::copy_nonoverlapping(writes.as_ptr(), written, writes.len());
        *nread = reads.len() as u8;
        *nwritten = writes.len() as u8;
        OK
    })
    .unwrap_or_else(|err| err)
}
unsafe fn operand_query(h: usize, p: *const cs_insn, kind: u32, occurrence: Option<u32>) -> i32 {
    info(h, p, |arch, x| {
        // The stable cs_op_count switch omits SuperH.
        let missing = arch == 16 && occurrence.is_none();
        if let Some(engine) = engine(h) {
            engine
                .err
                .store(if missing { HANDLE } else { OK }, Ordering::Relaxed);
        }
        if missing {
            return -1;
        }
        let d = &x.__bindgen_anon_1;
        let mut n = 0;
        let len = match arch {
            0 => d.arm.op_count,
            1 => d.arm64.op_count,
            2 => d.mips.op_count,
            4 => d.ppc.op_count,
            5 => d.sparc.op_count,
            6 => d.sysz.op_count,
            7 => d.xcore.op_count,
            10 => d.m680x.op_count,
            16 => d.sh.op_count,
            9 => d.tms320c64x.op_count,
            11 => 0,
            14 => d.bpf.op_count,
            15 => d.riscv.op_count,
            8 => d.m68k.op_count,
            17 => d.tricore.op_count,
            12 => d.mos65xx.op_count,
            13 => d.wasm.op_count,
            _ => d.x86.op_count,
        };
        for i in 0..usize::from(len) {
            let t = match arch {
                0 => d.arm.operands.get(i).map(|o| o.type_),
                1 => d.arm64.operands.get(i).map(|o| o.type_),
                2 => d.mips.operands.get(i).map(|o| o.type_),
                4 => d.ppc.operands.get(i).map(|o| o.type_),
                5 => d.sparc.operands.get(i).map(|o| o.type_),
                6 => d.sysz.operands.get(i).map(|o| o.type_),
                7 => d.xcore.operands.get(i).map(|o| o.type_),
                10 => d.m680x.operands.get(i).map(|o| o.type_),
                16 => d.sh.operands.get(i).map(|o| o.type_),
                9 => d.tms320c64x.operands.get(i).map(|o| o.type_),
                12 => d.mos65xx.operands.get(i).map(|o| o.type_),
                14 => d.bpf.operands.get(i).map(|o| o.type_),
                15 => d.riscv.operands.get(i).map(|o| o.type_),
                8 => d.m68k.operands.get(i).map(|o|o.type_),
                17 => d.tricore.operands.get(i).map(|o| o.type_),
                13 => d.wasm.operands.get(i).map(|o| o.type_),
                _ => d.x86.operands.get(i).map(|o| o.type_),
            };
            if t == Some(kind) {
                n += 1;
            }
            if occurrence == Some(n) {
                return i as i32;
            }
        }
        if occurrence.is_some() {
            -1
        } else {
            n as i32
        }
    })
    .unwrap_or(-1)
}
#[no_mangle]
pub unsafe extern "C" fn cs_op_count(h: usize, p: *const cs_insn, k: u32) -> i32 {
    operand_query(h, p, k, None)
}
#[no_mangle]
pub unsafe extern "C" fn cs_op_index(h: usize, p: *const cs_insn, k: u32, n: u32) -> i32 {
    operand_query(h, p, k, Some(n))
}
