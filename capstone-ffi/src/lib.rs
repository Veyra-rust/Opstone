//! Capstone 5.0.9 C entry points. Callers must follow the ownership and pointer
//! contracts of the stable C header. All decoder code resides in the safe opstone crate.
#![allow(clippy::missing_safety_doc)]
mod access;
#[allow(dead_code, non_camel_case_types, non_upper_case_globals)]
mod bindings;
mod bpf;
mod evm;
mod mos;
mod names;
mod riscv;
mod translate;
mod wasm;
use bindings::*;
use opstone::StreamState;
use std::{
    collections::HashMap,
    ffi::{c_char, c_int, c_void, CStr},
    ptr, slice,
    sync::{
        atomic::{AtomicU32, AtomicUsize, Ordering},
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
    data_mnemonic: String,
    callback: cs_skipdata_cb_t,
    user_data: usize,
    mnemonic: HashMap<u32, String>,
}
struct Engine {
    config: Mutex<Config>,
    state: Mutex<StreamState>,
    err: AtomicU32,
}
static ENGINES: LazyLock<Mutex<HashMap<usize, Arc<Engine>>>> = LazyLock::new(Default::default);
static NEXT: AtomicUsize = AtomicUsize::new(1);
fn engine(id: usize) -> Option<Arc<Engine>> {
    lock(&ENGINES).get(&id).cloned()
}
struct Extra {
    value: Box<cs_detail>,
}
struct Allocation {
    len: usize,
    detail: Vec<usize>,
}
#[derive(Default)]
struct Memory {
    blocks: HashMap<usize, Allocation>,
    details: HashMap<usize, Extra>,
}
static MEMORY: LazyLock<Mutex<Memory>> = LazyLock::new(Default::default);
fn empty_insn() -> cs_insn {
    unsafe { std::mem::zeroed() }
}
fn empty_extra() -> Extra {
    Extra {
        value: Box::new(unsafe { std::mem::zeroed() }),
    }
}
fn fix_detail(slot: &mut cs_insn, extra: Option<Extra>, pool: &mut Memory) -> usize {
    slot.detail = ptr::null_mut();
    if let Some(mut d) = extra {
        slot.detail = d.value.as_mut();
        let key = slot.detail as usize;
        pool.details.insert(key, d);
        key
    } else {
        0
    }
}
fn allocate(records: Vec<(cs_insn, Option<Extra>)>) -> *mut cs_insn {
    let mut memory = lock(&MEMORY);
    let mut owners = Vec::with_capacity(records.len());
    let v = records
        .into_iter()
        .map(|(mut slot, extra)| {
            owners.push(fix_detail(&mut slot, extra, &mut memory));
            slot
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let len = v.len();
    let p = Box::into_raw(v) as *mut cs_insn;
    memory.blocks.insert(
        p as usize,
        Allocation {
            len,
            detail: owners,
        },
    );
    p
}
#[no_mangle]
pub unsafe extern "C" fn cs_version(major: *mut c_int, minor: *mut c_int) -> u32 {
    if let Some(m) = major.as_mut() {
        *m = 5;
    }
    if let Some(m) = minor.as_mut() {
        *m = 0;
    }
    5 << 8
}
#[no_mangle]
pub extern "C" fn cs_support(query: c_int) -> bool {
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
    *out = 0;
    if translate::names(arch).is_none() {
        return ARCH;
    }
    if !translate::valid_mode(arch, mode) {
        return MODE;
    }
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let config = Config {
        arch,
        mode,
        syntax: 0,
        detail: false,
        skip: false,
        unsigned: false,
        data_mnemonic: ".byte".into(),
        callback: None,
        user_data: 0,
        mnemonic: HashMap::new(),
    };
    lock(&ENGINES).insert(
        id,
        Arc::new(Engine {
            config: Mutex::new(config),
            state: Mutex::default(),
            err: AtomicU32::new(OK),
        }),
    );
    *out = id;
    OK
}
#[no_mangle]
pub unsafe extern "C" fn cs_close(handle: *mut usize) -> u32 {
    let Some(handle) = handle.as_mut() else {
        return CSH;
    };
    if lock(&ENGINES).remove(handle).is_none() {
        return CSH;
    }
    *handle = 0;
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
unsafe fn copied_string(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| CStr::from_ptr(p).to_string_lossy().into_owned())
}
#[no_mangle]
pub unsafe extern "C" fn cs_option(handle: usize, option: u32, value: usize) -> u32 {
    if option == 4 {
        return OPTION;
    }
    let Some(h) = engine(handle) else {
        return CSH;
    };
    let mut cfg = lock(&h.config);
    let result = match option {
        1 | 3 if cfg.arch == 13 => OPTION,
        1 if matches!(cfg.arch, 0 | 1 | 11 | 14 | 15)
            || value == 0
            || (cfg.arch == 3 && matches!(value, 1 | 2 | 4))
            || (cfg.arch == 12 && value == 5) =>
        {
            cfg.syntax = value;
            OK
        }
        2 => {
            cfg.detail = value != 0;
            OK
        }
        3 if cfg.arch == 11 => OK,
        3 if cfg.arch == 15 && value & !7 == 0 => OK,
        3 if value <= u32::MAX as usize && translate::valid_mode(cfg.arch, value as u32) => {
            cfg.mode = if cfg.arch == 12 && value == 0 {
                // Stable MOS retains its selected CPU while clearing the long-width flags.
                if cfg.mode & 0x70 != 0 {
                    16
                } else {
                    cfg.mode
                }
            } else {
                value as u32
            };
            *lock(&h.state) = StreamState::default();
            OK
        }
        3 => OPTION,
        5 => {
            cfg.skip = value == 3;
            OK
        }
        6 => {
            if let Some(s) = (value as *const cs_opt_skipdata).as_ref() {
                cfg.data_mnemonic = copied_string(s.mnemonic).unwrap_or_else(|| ".byte".into());
                cfg.callback = s.callback;
                cfg.user_data = s.user_data as usize;
            }
            OK
        }
        7 => {
            if let Some(m) = (value as *const cs_opt_mnem).as_ref() {
                if let Some(s) = copied_string(m.mnemonic) {
                    cfg.mnemonic.insert(m.id, s);
                } else {
                    cfg.mnemonic.remove(&m.id);
                }
            }
            OK
        }
        8 => {
            cfg.unsigned = value != 0;
            OK
        }
        9 => OK,
        _ => OPTION,
    };
    h.err.store(result, Ordering::Relaxed);
    result
}
fn ctext(dst: &mut [c_char], s: &str) {
    for (d, &v) in dst.iter_mut().take(s.len()).zip(s.as_bytes()) {
        *d = v as c_char;
    }
    if let Some(last) = dst.last_mut() {
        *last = 0;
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
    state: &Mutex<StreamState>,
    code: &[u8],
    offset: usize,
    pc: u64,
) -> Option<(cs_insn, Option<Extra>, usize)> {
    let remaining = code.get(offset..)?;
    if remaining.is_empty() {
        return None;
    }
    let rec = translate::decode(
        cfg.arch,
        cfg.mode,
        remaining,
        pc,
        &mut lock(state),
        cfg.unsigned,
        cfg.syntax,
    );
    let mut slot = empty_insn();
    slot.address = pc;
    let (n, extra, skipped) = if let Some(rec) = rec {
        slot.id = rec.id;
        ctext(
            &mut slot.mnemonic,
            cfg.mnemonic.get(&rec.id).unwrap_or(&rec.mnemonic),
        );
        ctext(&mut slot.op_str, &rec.args);
        let extra = cfg.detail.then(|| Extra {
            value: Box::new(rec.detail),
        });
        (rec.size, extra, false)
    } else {
        let minimum = match cfg.arch {
            0 if cfg.mode & 16 != 0 => 2,
            0 | 1 => 4,
            14 => 8,
            15 if cfg.mode & 4 != 0 => 2,
            15 => 4,
            _ => 1,
        };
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
        ctext(&mut slot.mnemonic, &cfg.data_mnemonic);
        let text = remaining[..n.min(1 + slot.op_str.len() / 6)]
            .iter()
            .map(|b| format!("0x{b:02x}"))
            .collect::<Vec<_>>()
            .join(", ");
        ctext(&mut slot.op_str, &text);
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
    *out = ptr::null_mut();
    let Some(h) = engine(handle) else {
        return 0;
    };
    h.err.store(OK, Ordering::Relaxed);
    let Some(code) = bytes(code, size) else {
        return 0;
    };
    let cfg = lock(&h.config).clone();
    let state = Mutex::default();
    let mut records = Vec::new();
    let mut offset = 0;
    while offset < code.len() && (count == 0 || records.len() < count) {
        let Some((r, detail, advance)) = next(
            &cfg,
            &state,
            code,
            offset,
            address.wrapping_add(offset as u64),
        ) else {
            break;
        };
        offset += advance;
        records.push((r, detail));
    }
    let n = records.len();
    if n != 0 {
        *out = allocate(records);
    }
    n
}
#[no_mangle]
pub extern "C" fn cs_malloc(handle: usize) -> *mut cs_insn {
    let Some(h) = engine(handle) else {
        return ptr::null_mut();
    };
    let extra = lock(&h.config).detail.then(empty_extra);
    allocate(vec![(empty_insn(), extra)])
}
#[no_mangle]
pub unsafe extern "C" fn cs_free(p: *mut cs_insn, _count: usize) {
    let mut mem = lock(&MEMORY);
    if let Some(owner) = mem.blocks.remove(&(p as usize)) {
        for key in owner.detail {
            mem.details.remove(&key);
        }
        drop(Box::from_raw(ptr::slice_from_raw_parts_mut(p, owner.len)));
    }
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
    let cfg = lock(&h.config).clone();
    h.err.store(OK, Ordering::Relaxed);
    let Some(data) = bytes(*code, *size) else {
        return false;
    };
    let Some((mut r, e, advance)) = next(&cfg, &h.state, data, 0, *address) else {
        return false;
    };
    let mut mem = lock(&MEMORY);
    let Some(owner) = mem.blocks.get(&(slot as usize)) else {
        return false;
    };
    let old = owner.detail[0];
    mem.details.remove(&old);
    let key = fix_detail(&mut r, e, &mut mem);
    mem.blocks.get_mut(&(slot as usize)).unwrap().detail[0] = key;
    slot.write(r);
    *code = (*code).add(advance);
    *size -= advance;
    *address = address.wrapping_add(advance as u64);
    true
}
fn name(handle: usize, id: u32, kind: char) -> *const c_char {
    engine(handle)
        .and_then(|h| {
            let cfg = lock(&h.config);
            if cfg.arch == 3 && kind == 'r' && id == 25 {
                return Some(match cfg.mode {
                    2 => c"flags",
                    8 => c"rflags",
                    _ => c"eflags",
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
    if read.is_null() || written.is_null() || nread.is_null() || nwritten.is_null() {
        return DETAIL;
    }
    info(h, p, |arch, d| {
        if !matches!(arch, 0 | 1 | 3 | 14) {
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
        let d = &x.__bindgen_anon_1;
        let mut n = 0;
        let len = match arch {
            0 => d.arm.op_count,
            1 => d.arm64.op_count,
            11 => 0,
            14 => d.bpf.op_count,
            15 => d.riscv.op_count,
            12 => d.mos65xx.op_count,
            13 => d.wasm.op_count,
            _ => d.x86.op_count,
        };
        for i in 0..usize::from(len) {
            let t = match arch {
                0 => d.arm.operands.get(i).map(|o| o.type_),
                1 => d.arm64.operands.get(i).map(|o| o.type_),
                12 => d.mos65xx.operands.get(i).map(|o| o.type_),
                14 => d.bpf.operands.get(i).map(|o| o.type_),
                15 => d.riscv.operands.get(i).map(|o| o.type_),
                13 => d.wasm.operands.get(i).map(|o| o.type_),
                _ => d.x86.operands.get(i).map(|o| o.type_),
            };
            if t == Some(kind) {
                n += 1;
                if occurrence == Some(n) {
                    return i as i32;
                }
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
