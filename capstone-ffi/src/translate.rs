//! Translation into the stable 5.0.9 ID space and public record layouts.
use crate::bindings::*;
struct Common(
    Option<&'static [u16]>,
    Option<&'static [u16]>,
    Option<&'static [u8]>,
);
#[path = "arm_encoding.rs"]
mod arm_encoding;
pub(crate) use arm_encoding::writer_uid;
#[path = "arm_printer.rs"]
mod arm_printer;
#[path = "arm_sysregs.rs"]
mod arm_sysregs;
#[path = "arm_types.rs"]
mod arm_types;
struct EncodingMeta(&'static [u16], &'static [u16], &'static [u8], &'static [u8]);
#[path = "common.rs"]
mod common;
#[path = "encodings.rs"]
mod encodings;
#[path = "sysregs.rs"]
mod sysregs;
use crate::names::*;
use opstone::{aarch64 as a64, arm, x86, Backend, Endian, Flow, StreamState};
use std::collections::HashMap;
use std::ffi::CStr;
use std::sync::OnceLock;

pub(crate) struct Names {
    insns: &'static [Option<&'static CStr>],
    regs: &'static [Option<&'static CStr>],
    groups: &'static [Option<&'static CStr>],
    insn_index: OnceLock<HashMap<&'static str, u32>>,
    reg_index: OnceLock<HashMap<&'static str, u32>>,
}
impl Names {
    const fn new(
        insns: &'static [Option<&'static CStr>],
        regs: &'static [Option<&'static CStr>],
        groups: &'static [Option<&'static CStr>],
    ) -> Self {
        Self {
            insns,
            regs,
            groups,
            insn_index: OnceLock::new(),
            reg_index: OnceLock::new(),
        }
    }
    fn index(table: &'static [Option<&'static CStr>]) -> HashMap<&'static str, u32> {
        table
            .iter()
            .enumerate()
            .filter_map(|(i, n)| Some((n.as_ref()?.to_str().ok()?, i as u32)))
            .collect()
    }
    pub(crate) fn id(&self, n: &str) -> Option<u32> {
        self.insn_index
            .get_or_init(|| Self::index(self.insns))
            .get(n)
            .copied()
    }
    pub(crate) fn reg(&self, n: Option<&str>) -> u32 {
        let index = self.reg_index.get_or_init(|| Self::index(self.regs));
        let n = n.unwrap_or("");
        index
            .get(n)
            .or_else(|| {
                index.get(match n {
                    "r13" => "sp",
                    "r14" => "lr",
                    "r15" => "pc",
                    "r9" => "sb",
                    "r10" => "sl",
                    "r11" => "fp",
                    "r12" => "ip",
                    "x29" => "fp",
                    "x30" => "lr",
                    "rflags" => "eflags",
                    "eflags" | "flags" => "rflags",
                    _ => "",
                })
            })
            .copied()
            .unwrap_or(0)
    }
    pub fn lookup(&self, kind: char, id: u32) -> Option<&'static CStr> {
        let table = match kind {
            'i' => self.insns,
            'r' => self.regs,
            _ => self.groups,
        };
        table.get(id as usize).copied().flatten()
    }
}
static ARM: Names = Names::new(ARM_INSN, ARM_REG, ARM_GROUP);
static A64: Names = Names::new(ARM64_INSN, ARM64_REG, ARM64_GROUP);
#[allow(dead_code)]
pub(crate) static MOS: Names = Names::new(MOS_INSN, MOS_REG, MOS_GROUP);
#[path = "powerpc_names.rs"]
mod powerpc_names;
static POWERPC: Names = Names::new(powerpc_names::INS, powerpc_names::REG, powerpc_names::GRP);
#[path = "mips_names.rs"]
mod mips_names;
static MIPS: Names = Names::new(mips_names::INS, mips_names::REG, mips_names::GRP);
#[path = "sparc_names.rs"]
mod sparc_names;
static SPARC: Names = Names::new(sparc_names::INS, sparc_names::REG, sparc_names::GRP);
#[path = "riscv_names.rs"]
mod riscv_names;
#[rustfmt::skip]
#[path = "tricore_names.rs"]
mod tricore_names;
#[rustfmt::skip]
#[path = "m68k_names.rs"]
mod m68k_names;
static M68K: Names = Names::new(m68k_names::INS,m68k_names::REG,m68k_names::GRP);
static TRICORE: Names = Names::new(tricore_names::INS, tricore_names::REG, tricore_names::GRP);
static RISCV: Names = Names::new(riscv_names::INS, riscv_names::REG, riscv_names::GRP);
static WASM: Names = Names::new(WASM_INSN, WASM_REG, WASM_GROUP);
#[path = "bpf_names.rs"]
mod bpf_names;
static BPF_CLASSIC: Names = Names::new(
    bpf_names::CLASSIC_INSN,
    bpf_names::CLASSIC_REG,
    bpf_names::GROUP,
);
pub(crate) static BPF_EXTENDED: Names =
    Names::new(bpf_names::EXT_INSN, bpf_names::EXT_REG, bpf_names::GROUP);
static C64X: Names = Names::new(C64X_INSN, C64X_REG, C64X_GROUP);
#[path = "m680x_names.rs"]
mod m680x_names;
static M680X: Names = Names::new(m680x_names::INS, m680x_names::REG, m680x_names::GRP);
#[rustfmt::skip]
#[path = "sh_names.rs"]
mod sh_names;
static SH: Names = Names::new(sh_names::INS, sh_names::REG, sh_names::GRP);
static XCORE: Names = Names::new(XCORE_INSN, XCORE_REG, XCORE_GROUP);
static EVM: Names = Names::new(EVM_INSN, EVM_REG, EVM_GROUP);
static X86: Names = Names::new(X86_INSN, X86_REG, X86_GROUP);
#[path = "systemz_names.rs"]
mod systemz_names;
static SYSTEMZ: Names = Names::new(systemz_names::INS, systemz_names::REG, systemz_names::GRP);
pub fn names(arch: u32) -> Option<&'static Names> {
    match arch {
        0 => Some(&ARM),
        1 => Some(&A64),
        2 => Some(&MIPS),
        3 => Some(&X86),
        4 => Some(&POWERPC),
        5 => Some(&SPARC),
        6 => Some(&SYSTEMZ),
        7 => Some(&XCORE),
        10 => Some(&M680X),
        16 => Some(&SH),
        9 => Some(&C64X),
        11 => Some(&EVM),
        12 => Some(&MOS),
        13 => Some(&WASM),
        14 => Some(&BPF_CLASSIC),
        15 => Some(&RISCV),
        8 => Some(&M68K),
        17 => Some(&TRICORE),
        _ => None,
    }
}
pub fn valid_mode(arch: u32, mode: u32) -> bool {
    match arch {
        0 => mode & !(0x8000_0000 | 16 | 32 | 64) == 0,
        1 => mode & !0x8000_0000 == 0,
        2 => mode & !0x8000_00fc == 0,
        3 => mode & !14 == 0,
        4 => mode & !0x8000_009c == 0,
        5 => mode & !0x8000_0010 == 0,
        6 | 7 | 9 => mode & !0x8000_0000 == 0,
        10 => opstone::m680x::Cpu::from_mode(mode).is_some(),
        16 => opstone::sh::SuperH::from_mode(mode).is_some(),
        11 | 13 => mode == 0,
        12 => mode & !0x6e == 0,
        14 => mode & !0x8000_0001 == 0,
        15 => mode & !7 == 0,
        8 => mode & !0x8000_007e == 0,
        17 => mode & !0xfe == 0,
        _ => false,
    }
}

pub struct Record {
    pub id: u32,
    raw: Option<u16>,
    arm_common: Option<&'static [Common]>,
    pub size: usize,
    pub mnemonic: String,
    pub args: String,
    pub detail: cs_detail,
    pub reads: Vec<u16>,
    pub writes: Vec<u16>,
}
impl Record {
    pub(crate) fn new(id: u32, size: usize, mnemonic: &str, args: String) -> Self {
        // All fields in cs_detail are C arithmetic types, boolean or unions that accept zero.
        Self {
            id,
            raw: None,
            arm_common: None,
            size,
            mnemonic: mnemonic.to_owned(),
            args,
            detail: unsafe { std::mem::zeroed() },
            reads: vec![],
            writes: vec![],
        }
    }
    pub(crate) fn group(&mut self, group: u8) {
        let n = usize::from(self.detail.groups_count);
        if n < self.detail.groups.len() && !self.detail.groups[..n].contains(&group) {
            self.detail.groups[n] = group;
            self.detail.groups_count += 1;
        }
    }
    fn flow(&mut self, flow: Flow) {
        match flow {
            Flow::Call => self.group(2),
            Flow::Return => self.group(3),
            Flow::Jump | Flow::Conditional => self.group(1),
            _ => {}
        }
    }
    pub(crate) fn implicit(&mut self, read: &[u16], written: &[u16]) {
        for (&r, slot) in read.iter().zip(self.detail.regs_read.iter_mut()) {
            *slot = r;
            self.detail.regs_read_count += 1;
        }
        for (&r, slot) in written.iter().zip(self.detail.regs_write.iter_mut()) {
            *slot = r;
            self.detail.regs_write_count += 1;
        }
    }
}
fn regset<T: Copy>(regs: &[T], f: impl Fn(T) -> u32) -> Vec<u16> {
    let mut out = Vec::new();
    for r in regs {
        let id = f(*r) as u16;
        if id != 0 && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}
fn add_hash_to_target(args: &mut String) {
    let offset = args.rfind(", ").map_or(0, |n| n + 2);
    if args[offset..].starts_with("0x")
        || args[offset..]
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_digit())
    {
        args.insert(offset, '#');
    }
}
#[path = "aarch64_stable.rs"]
mod aarch64_stable;
#[path = "x86_stable.rs"]
mod x86_stable;
fn arm_record(
    bytes: &[u8],
    pc: u64,
    mode: u32,
    endian: Endian,
    stream: &mut StreamState,
    syntax: usize,
    unsigned: bool,
) -> Option<Record> {
    if let Some(r) = arm_printer::status_write(bytes, mode, syntax) {
        return Some(r);
    }
    let thumb = mode & 16 != 0;
    let engine = arm::Arm::new(
        if thumb {
            arm::Mode::Thumb
        } else {
            arm::Mode::Arm
        },
        endian,
    )
    .with_mclass(mode & 32 != 0)
    .with_v8(mode & 64 != 0);
    let before = *stream;
    let i = engine
        .decode_capstone5_with_state(bytes, pc, stream)
        .ok()
        .filter(|i| {
            // The later native table has MVE instructions in space used by
            // generic coprocessor operations in the released Thumb decoder.
            mode & 32 == 0
                || !thumb
                || i.id.name().and_then(|name| ARM.id(name)).is_some_and(|id| {
                    !matches!(i.id.name(), Some("vldr" | "vstr"))
                        || arm_encoding::lookup(mode, bytes, i.size(), id).is_some()
                })
        })
        .or_else(|| {
            if mode & (32 | 64) != 0 {
                let mut candidate_state = before;
                let other = engine.with_mclass(false).with_v8(false);
                if let Ok(i) = other.decode_capstone5_with_state(bytes, pc, &mut candidate_state) {
                    let name = i.id.name()?;
                    let cp = i.operands.iter().find_map(|op| match op.value {
                        arm::OperandValue::PImmediate(n) => Some(n),
                        _ => None,
                    });
                    let memory = i
                        .operands
                        .iter()
                        .any(|op| matches!(op.value, arm::OperandValue::Memory(_)));
                    let allowed = if let Some(n) = cp {
                        mode & 64 == 0 || n == 14 || (n == 15 && !memory)
                    } else {
                        mode & 32 != 0 && (name.starts_with('v') || matches!(name, "msr" | "mrs"))
                    };
                    if allowed
                        && ARM.id(name).is_some_and(|id| {
                            arm_encoding::lookup(mode, bytes, i.size(), id).is_some()
                        })
                    {
                        *stream = candidate_state;
                        return Some(i);
                    }
                }
            }
            if thumb {
                let data = *bytes.first_chunk::<2>()?;
                let w = if endian == Endian::Big {
                    u16::from_be_bytes(data)
                } else {
                    u16::from_le_bytes(data)
                };
                // Stable Thumb emits a nested IT as a soft failure and retains
                // the prior predicate for the next instruction.
                if w & 0xff00 == 0xbf00 && w & 15 != 0 {
                    *stream = before;
                    stream.advance_soft_failed(pc, 2);
                    return engine.decode_one(bytes, pc).ok();
                }
                return None;
            }
            let b = *bytes.first_chunk::<4>()?;
            let word = if endian == Endian::Big {
                u32::from_be_bytes(b)
            } else {
                u32::from_le_bytes(b)
            };
            // MVN register forms and an unshifted MOV allow nonzero Rn in 5.0.9.
            if word >> 28 == 15
                || word & 0x0e00_0000 != 0
                || !matches!((word >> 21) & 15, 13 | 15)
                || word & 0xf0000 == 0
                || ((word >> 21) & 15 == 13
                    && (word & 0xff0 != 0
                        || !matches!(word >> 12 & 15, 0..=3 | 9 | 12)
                        || !matches!(word & 15, 0..=3 | 9 | 12)))
                || (word & 0x90 == 0x90)
            {
                return None;
            }
            let normalized = word & !0xf0000;
            let data = if endian == Endian::Big {
                normalized.to_be_bytes()
            } else {
                normalized.to_le_bytes()
            };
            engine.decode_next(&data, pc, stream).ok()
        })?;
    let m = i.mnemonic();
    let plain = m.split('.').next()?;
    if matches!(i.id.name(), Some("vmrs" | "vmsr"))
        && !ARM
            .id(i.id.name()?)
            .is_some_and(|id| arm_encoding::lookup(mode, bytes, i.size(), id).is_some())
    {
        return None;
    }
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let id = ARM
        .id(plain)
        .or_else(|| {
            const CC: [&str; 14] = [
                "eq", "ne", "hs", "lo", "mi", "pl", "vs", "vc", "hi", "ls", "ge", "lt", "gt", "le",
            ];
            let mut name = plain;
            if let Some(s) = i.condition.and_then(|cc| CC.get(cc as usize)) {
                name = name.strip_suffix(s).unwrap_or(name);
            }
            ARM.id(name).or_else(|| ARM.id(name.strip_suffix('s')?))
        })
        .or_else(|| ARM.id(i.id.name()?))?;
    let mut legacy_args = String::with_capacity(args.len());
    for part in args.split_inclusive(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        let n = part
            .trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .len();
        legacy_args.push_str(match (syntax, &part[..n]) {
            (_, "APSR_nzcv") => "apsr_nzcv",
            (3, v) => v,
            (_, "r9") => "sb",
            (_, "r10") => "sl",
            (_, "r11") => "fp",
            (_, "r12") => "ip",
            (_, v) => v,
        });
        legacy_args.push_str(&part[n..]);
    }
    let args = if unsigned
        && !i
            .operands
            .iter()
            .any(|op| matches!(op.value, arm::OperandValue::Memory(_)))
    {
        let mut text = legacy_args;
        for op in &i.operands {
            if let arm::OperandValue::Immediate(imm) = op.value {
                if imm < 0 {
                    let spelling = if imm.unsigned_abs() > 9 {
                        format!("#-0x{:x}", imm.unsigned_abs())
                    } else {
                        format!("#{imm}")
                    };
                    text = text.replace(&spelling, &format!("#0x{:x}", imm as u32));
                }
            }
        }
        text
    } else {
        legacy_args
    };
    let mut r = Record::new(id, i.size(), m, args);
    let lo = |part: &[u8]| {
        let b = [part[0], part[1]];
        if endian == Endian::Big {
            u16::from_be_bytes(b)
        } else {
            u16::from_le_bytes(b)
        }
    };
    let first = lo(&bytes[..2]);
    let vector = m.starts_with('v');
    let neon = if thumb {
        matches!(first >> 8, 0xef | 0xff | 0xf9)
    } else {
        let w = if endian == Endian::Big {
            u32::from_be_bytes(bytes[..4].try_into().ok()?)
        } else {
            u32::from_le_bytes(bytes[..4].try_into().ok()?)
        };
        matches!(w >> 25, 0x79 | 0x7a)
    };
    r.arm_common = Some(if vector && neon {
        arm_types::NEON
    } else if vector {
        arm_types::VFP
    } else if !thumb {
        arm_types::A32
    } else if i.size() == 2 {
        arm_types::T16
    } else {
        arm_types::T32
    });
    let reg = |v: arm::Register| ARM.reg(v.name());
    r.reads = regset(&i.registers_read, reg);
    r.writes = regset(&i.registers_written, reg);
    let d = unsafe { &mut r.detail.__bindgen_anon_1.arm };
    d.cc = u32::from(i.condition.unwrap_or(14)) + 1;
    d.update_flags = i.updates_flags;
    let has_writeback = i.writeback
        && (i.operands.iter().any(|o| {
            matches!(
                o.value,
                arm::OperandValue::Memory(_) | arm::OperandValue::RegisterList(_)
            )
        }) || r.args.contains("!"));
    d.writeback = has_writeback;
    if let Some((_, suffix)) = m.split_once('.') {
        d.vector_data = arm_types::vector_data(suffix);
        d.vector_size = suffix.parse::<i32>().unwrap_or(0);
    }
    if let Some(barrier) = i.barrier {
        if matches!(plain, "dmb" | "dsb") {
            d.mem_barrier = u32::from(barrier.option) + 1;
        }
    }
    if let Some(mask) = i.cps_flags {
        d.cps_mode = if plain == "cpsie" { 2 } else { 3 };
        d.cps_flag = u32::from(mask);
    }
    let mut explicit_reads = Vec::new();
    let mut explicit_writes = Vec::new();
    for op in &i.operands {
        let mut emit = |value: arm::OperandValue| {
            let Some(dst) = d.operands.get_mut(d.op_count as usize) else {
                return;
            };
            d.op_count += 1;
            dst.vector_index = -1;
            dst.neon_lane = -1;
            dst.access = op.access.0;
            let shift = if let arm::OperandValue::Memory(mem) = value {
                mem.shift.or(op.shift)
            } else {
                op.shift
            };
            if let Some(shift) = shift {
                use arm::{ShiftAmount as A, ShiftKind as S};
                let kind = match shift.kind {
                    S::Asr => 1,
                    S::Lsl => 2,
                    S::Lsr => 3,
                    S::Ror => 4,
                    S::Rrx => 5,
                    S::Uxtw => 0,
                };
                match shift.amount {
                    A::Register(v) => {
                        dst.shift.type_ = kind + 5;
                        dst.shift.value = reg(v);
                    }
                    A::Immediate(v) => {
                        dst.shift.type_ = kind;
                        dst.shift.value = u32::from(v);
                    }
                }
            }
            match value {
                arm::OperandValue::Register(v) => {
                    let id = reg(v);
                    dst.type_ = ARM_OP_REG;
                    dst.__bindgen_anon_1.reg = id as i32;
                    if op.access.reads() {
                        explicit_reads.push(id as u16);
                    }
                    if op.access.writes() {
                        explicit_writes.push(id as u16);
                    }
                }
                arm::OperandValue::Immediate(v) => {
                    dst.type_ = ARM_OP_IMM;
                    dst.__bindgen_anon_1.imm = v as i32;
                    dst.access = 0;
                }
                arm::OperandValue::FloatingPoint(v) => {
                    dst.type_ = ARM_OP_FP;
                    dst.__bindgen_anon_1.fp = v;
                }
                arm::OperandValue::CImmediate(v) => {
                    dst.type_ = ARM_OP_CIMM;
                    dst.__bindgen_anon_1.imm = v as i32;
                }
                arm::OperandValue::PImmediate(v) => {
                    dst.type_ = ARM_OP_PIMM;
                    dst.__bindgen_anon_1.imm = v as i32;
                }
                arm::OperandValue::Memory(v) => {
                    dst.type_ = ARM_OP_MEM;
                    d.post_index = v.post_index;
                    dst.subtracted = v.subtract && v.index.is_some();
                    let base = reg(v.base);
                    let index = v.index.map_or(0, reg);
                    explicit_reads.extend([base as u16, index as u16]);
                    dst.__bindgen_anon_1.mem = arm_op_mem {
                        base,
                        index,
                        disp: if v.alignment != 0 {
                            i32::from(v.alignment)
                        } else {
                            v.displacement
                        },
                        scale: if v.subtract { -1 } else { 1 },
                        lshift: 0,
                    };
                }
                arm::OperandValue::SystemRegister(v) => {
                    dst.type_ = ARM_OP_SYSREG;
                    dst.access = 0;
                    dst.__bindgen_anon_1.reg = v
                        .name
                        .and_then(arm_sysregs::named_register)
                        .unwrap_or(i32::from(v.sysm));
                }
                arm::OperandValue::StatusRegisterMask { register, mask } => {
                    dst.type_ = ARM_OP_SYSREG;
                    dst.access = 0;
                    dst.__bindgen_anon_1.reg = match register {
                        arm::Register::CPSR => i32::from(mask) << 4,
                        arm::Register::APSR => match mask {
                            4 => 257,
                            8 => 258,
                            12 => 259,
                            _ => 256,
                        },
                        _ => i32::from(mask),
                    };
                }
                arm::OperandValue::SetEndian(v) => {
                    dst.type_ = ARM_OP_SETEND;
                    dst.__bindgen_anon_1.setend = if v == Endian::Big { 1 } else { 2 };
                }
                arm::OperandValue::VectorElement { reg: v, lane } => {
                    dst.type_ = ARM_OP_REG;
                    dst.__bindgen_anon_1.reg = reg(v) as i32;
                    dst.vector_index = lane.into();
                }
                _ => {}
            }
        };
        match op.value {
            arm::OperandValue::RegisterList(mask) => {
                for n in 0..16 {
                    if mask & (1 << n) != 0 {
                        let name = if n == 13 {
                            "sp".into()
                        } else if n == 14 {
                            "lr".into()
                        } else if n == 15 {
                            "pc".into()
                        } else {
                            format!("r{n}")
                        };
                        let Some(dst) = d.operands.get_mut(d.op_count as usize) else {
                            break;
                        };
                        d.op_count += 1;
                        dst.type_ = ARM_OP_REG;
                        dst.vector_index = -1;
                        dst.neon_lane = -1;
                        dst.access = op.access.0;
                        dst.__bindgen_anon_1.reg = ARM.reg(Some(&name)) as i32;
                    }
                }
            }
            arm::OperandValue::VectorList {
                first,
                count,
                stride,
                lane,
                ..
            } => {
                for n in 0..count {
                    emit(arm::OperandValue::Register(
                        i.vector_register(first, stride, n),
                    ));
                }
                if let Some(lane) = lane {
                    let end = d.op_count as usize;
                    for slot in &mut d.operands[end.saturating_sub(count as usize)..end] {
                        slot.neon_lane = lane as i8;
                    }
                }
            }
            v => emit(v),
        }
    }
    if i.target.is_some() {
        add_hash_to_target(&mut r.args);
    }
    let is_neon_memory = plain
        .strip_prefix("vld")
        .or_else(|| plain.strip_prefix("vst"))
        .is_some_and(|n| matches!(n, "1" | "2" | "3" | "4"));
    if is_neon_memory {
        d.writeback = r.args.ends_with('!');
        d.post_index = false;
    }
    if let Some((_, suffix)) = r.args.rsplit_once("], ") {
        if !suffix.starts_with('[') && d.op_count > 0 && usize::from(d.op_count) < d.operands.len()
        {
            let n = usize::from(d.op_count) - 1;
            if d.operands[n].type_ == ARM_OP_MEM {
                let mut mem = unsafe { d.operands[n].__bindgen_anon_1.mem };
                let dst = &mut d.operands[n + 1];
                dst.vector_index = -1;
                dst.neon_lane = -1;
                if mem.index != 0 {
                    dst.type_ = ARM_OP_REG;
                    dst.__bindgen_anon_1.reg = mem.index as i32;
                    dst.access = 1;
                    dst.subtracted = mem.scale < 0;
                    mem.index = 0;
                    mem.scale = 1;
                } else if suffix.starts_with('{') {
                    dst.type_ = ARM_OP_IMM;
                    dst.__bindgen_anon_1.imm = mem.disp;
                    mem.disp = 0;
                } else if suffix.starts_with('#') {
                    dst.type_ = ARM_OP_IMM;
                    let coprocessor = plain.starts_with("ldc") || plain.starts_with("stc");
                    let signed_offset = thumb || coprocessor;
                    dst.__bindgen_anon_1.imm = if signed_offset {
                        mem.disp
                    } else {
                        mem.disp.saturating_abs()
                    };
                    dst.subtracted = !signed_offset && suffix.starts_with("#-");
                    mem.disp = 0;
                }
                if dst.type_ != 0 {
                    let shift = d.operands[n].shift;
                    d.operands[n + 1].shift = shift;
                    d.operands[n].shift.type_ = 0;
                    d.operands[n].shift.value = 0;
                    d.operands[n].subtracted = false;
                    mem.scale = 1;
                    d.op_count += 1;
                    d.operands[n].__bindgen_anon_1.mem = mem;
                }
            }
        }
    }
    if matches!(
        plain,
        "ldrbt" | "ldrht" | "ldrsbt" | "ldrsht" | "ldrt" | "strbt" | "strht" | "strt"
    ) {
        d.writeback = false;
        d.post_index = false;
    }
    if plain.starts_with("srs") {
        d.writeback = r.args.contains("sp!");
    }
    if plain.starts_with("vsel")
        || matches!(
            plain,
            "vcvta"
                | "vcvtn"
                | "vcvtp"
                | "vcvtm"
                | "vrinta"
                | "vrintn"
                | "vrintp"
                | "vrintm"
                | "vmaxnm"
                | "vminnm"
        )
    {
        d.vector_data = 0;
    }
    d.usermode = i.user_mode_registers;
    if matches!(plain, "ldrd" | "strd") {
        d.post_index = false;
    }
    if matches!(
        plain,
        "ldc" | "ldc2" | "stc" | "stc2" | "ldcl" | "ldc2l" | "stcl" | "stc2l"
    ) && r.args.contains("], #")
    {
        d.writeback = true;
    }
    if matches!(plain, "vrintz" | "vrintx")
        && (r.args.starts_with('q') || (neon && r.args.starts_with('d')))
    {
        d.vector_data = 0;
    }
    if i.id.name() == Some("vmsr") {
        d.update_flags = false;
    }
    if let Some(barrier) = i.barrier {
        if barrier.name.is_none() && barrier.option <= 9 {
            r.args = format!("#{}", barrier.option);
        }
    }
    let ir: Vec<_> = r
        .reads
        .iter()
        .copied()
        .filter(|n| !explicit_reads.contains(n))
        .collect();
    let iw: Vec<_> = r
        .writes
        .iter()
        .copied()
        .filter(|n| !explicit_writes.contains(n))
        .collect();
    r.implicit(&ir, &iw);
    r.flow(i.flow);
    if thumb
        && mode & 32 != 0
        && matches!(i.id.name(), Some("mrs" | "msr"))
        && i.operands.iter().any(|op| {
            matches!(op.value, arm::OperandValue::SystemRegister(reg)
            if !reg.banked && arm_sysregs::mclass_name(reg.sysm as u8).is_none())
        })
    {
        arm_printer::soft_thumb_mask(&mut r, i.id.name() == Some("msr"));
    }
    Some(r)
}

pub(super) fn decode(
    cfg: &crate::Config,
    bytes: &[u8],
    pc: u64,
    stream: &mut StreamState,
) -> Option<Record> {
    let (arch, mode, syntax, unsigned) = (cfg.arch, cfg.mode, cfg.syntax, cfg.unsigned);
    let endian = if mode >> 31 != 0 {
        Endian::Big
    } else {
        Endian::Little
    };
    let mut r = match arch {
        0 => arm_record(bytes, pc, mode, endian, stream, syntax, unsigned),
        1 => aarch64_stable::decode(bytes, pc, endian, unsigned),
        3 => x86_stable::decode(bytes, pc, mode, syntax, unsigned),
        6 => crate::systemz::decode(bytes, pc),
        7 => crate::xcore::decode(bytes, pc),
        10 => crate::m680x::decode(bytes, pc, mode, unsigned),
        16 => crate::sh::decode(bytes, pc, mode),
        9 => crate::tms320c64x::decode(bytes, pc, endian, cfg.detail),
        11 => crate::evm::decode(bytes, pc),
        12 => crate::mos::decode(bytes, pc, mode, syntax),
        13 => crate::wasm::decode(bytes, pc),
        14 => crate::bpf::decode(bytes, pc, mode, endian),
        2 => crate::mips::decode(bytes, pc, mode, endian),
        4 => crate::powerpc::decode(bytes, pc, mode, endian, syntax),
        5 => crate::sparc::decode(bytes, pc, mode),
        15 => crate::riscv::decode(bytes, pc, mode),
        8 => crate::m68k::decode(bytes,pc,mode),
        17 => crate::tricore::decode(bytes, pc, mode),
        _ => None,
    }?;
    let table = match arch {
        0 if mode & 16 != 0 => common::THUMB,
        0 => common::ARM,
        1 => common::ARM64,
        3 => common::X86,
        _ => &[],
    };
    let table = r.arm_common.unwrap_or(table);
    if let Some(Common(read, write, groups)) = table.get(r.id as usize) {
        if let Some(v) = read {
            r.detail.regs_read_count = 0;
            r.implicit(v, &[]);
        }
        if let Some(v) = write {
            r.detail.regs_write_count = 0;
            r.implicit(&[], v);
        }
        if let Some(v) = groups {
            r.detail.groups_count = 0;
            for &g in *v {
                r.group(g);
            }
        }
    }
    if let Some(index) = r.raw {
        let entry = match arch {
            1 => aarch64_stable::encoding(index),
            3 => encodings::X86
                .get(usize::from(index))
                .filter(|&&v| v != 0)
                .map(|&row| &encodings::METADATA[usize::from(row)]),
            _ => None,
        };
        if let Some(EncodingMeta(read, write, groups, access)) = entry {
            r.detail.regs_read_count = 0;
            r.detail.regs_write_count = 0;
            r.detail.groups_count = 0;
            r.implicit(read, write);
            for &g in *groups {
                r.group(g);
            }
            if arch == 1 {
                let d = unsafe { &mut r.detail.__bindgen_anon_1.arm64 };
                d.update_flags = write.contains(&(A64.reg(Some("nzcv")) as u16));
                for (k, op) in d
                    .operands
                    .iter_mut()
                    .take(usize::from(d.op_count))
                    .enumerate()
                {
                    let m = r.mnemonic.as_str();
                    let literal = matches!(
                        m,
                        "mov"
                            | "shll"
                            | "shll2"
                            | "ld1"
                            | "cmeq"
                            | "cmge"
                            | "cmgt"
                            | "cmle"
                            | "cmlt"
                            | "fcmeq"
                            | "fcmge"
                            | "fcmgt"
                            | "fcmle"
                            | "fcmlt"
                            | "fcmp"
                            | "fcmpe"
                    ) && matches!(op.type_, ARM64_OP_IMM | ARM64_OP_FP);
                    op.access = if m == "sys" {
                        1
                    } else if literal || matches!(m, "dc" | "at" | "ic" | "tlbi") {
                        0
                    } else {
                        access.get(k).copied().unwrap_or(0)
                    };
                }
            }
        }
    }
    if arch == 0 {
        arm_printer::prepare(&mut r, mode, bytes, unsigned);
        arm_encoding::finish(&mut r, mode, bytes);
        arm_printer::finish(&mut r, mode, bytes);
    }
    if arch == 3 {
        x86_stable::finish(&mut r, mode, syntax);
    }
    Some(r)
}
