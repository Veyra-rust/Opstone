//! Translation into the stable 5.0.9 ID space and public record layouts.
use crate::bindings::*;
struct Common(
    Option<&'static [u16]>,
    Option<&'static [u16]>,
    Option<&'static [u8]>,
);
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
static WASM: Names = Names::new(WASM_INSN, WASM_REG, WASM_GROUP);
#[path = "riscv_names.rs"]
mod riscv_names;
static RISCV: Names = Names::new(riscv_names::INS, riscv_names::REG, riscv_names::GRP);
#[path = "bpf_names.rs"]
mod bpf_names;
static BPF_CLASSIC: Names = Names::new(
    bpf_names::CLASSIC_INSN,
    bpf_names::CLASSIC_REG,
    bpf_names::GROUP,
);
pub(crate) static BPF_EXTENDED: Names =
    Names::new(bpf_names::EXT_INSN, bpf_names::EXT_REG, bpf_names::GROUP);
static EVM: Names = Names::new(EVM_INSN, EVM_REG, EVM_GROUP);
static X86: Names = Names::new(X86_INSN, X86_REG, X86_GROUP);
pub fn names(arch: u32) -> Option<&'static Names> {
    match arch {
        0 => Some(&ARM),
        1 => Some(&A64),
        3 => Some(&X86),
        11 => Some(&EVM),
        12 => Some(&MOS),
        13 => Some(&WASM),
        14 => Some(&BPF_CLASSIC),
        15 => Some(&RISCV),
        _ => None,
    }
}
pub fn valid_mode(arch: u32, mode: u32) -> bool {
    match arch {
        0 => mode & !(0x8000_0000 | 16 | 32 | 64) == 0,
        1 => mode & !0x8000_0000 == 0,
        3 => mode & !14 == 0,
        11 | 13 => mode == 0,
        12 => mode & !0x6e == 0,
        14 => mode & !0x8000_0001 == 0,
        15 => mode & !7 == 0,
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
fn aarch64(bytes: &[u8], pc: u64, endian: Endian, unsigned: bool) -> Option<Record> {
    let i = a64::AArch64 {
        endian,
        unsigned_immediates: unsigned,
        ..Default::default()
    }
    .decode_one(bytes, pc)
    .ok()?;
    let m = i.mnemonic();
    let stem = m.split('.').next()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let args = args
        .to_ascii_lowercase()
        .replace("{ ", "{")
        .replace(" }", "}");
    let mut r = Record::new(A64.id(m).or_else(|| A64.id(stem))?, 4, m, args);
    r.raw = Some(i.raw_opcode());
    let reg = |x: a64::Register| A64.reg(x.name());
    r.reads = regset(&i.registers_read, reg);
    r.writes = regset(&i.registers_written, reg);
    let d = unsafe { &mut r.detail.__bindgen_anon_1.arm64 };
    d.cc = i.condition.map_or(0, |c| u32::from(c) + 1);
    d.update_flags = i.updates_flags;
    d.writeback = i.writeback
        && i.operands
            .iter()
            .any(|o| matches!(o.value, a64::OperandValue::Memory(_)));
    d.post_index = r.args.contains("], ");
    d.writeback = d.post_index || r.args.contains("]!");
    r.detail.writeback = d.writeback;
    for (op, dst) in i.operands.iter().zip(&mut d.operands) {
        d.op_count += 1;
        dst.vector_index = op.lane.unwrap_or(-1);
        dst.vas = match (op.arrangement >> 8, op.arrangement & 255) {
            (16, 8) => 1,
            (8, 8) => 2,
            (4, 8) => 3,
            (0 | 1, 8) => 4,
            (8, 16) => 5,
            (4, 16) => 6,
            (2, 16) => 7,
            (0 | 1, 16) => 8,
            (4, 32) => 9,
            (2, 32) => 10,
            (0 | 1, 32) => 11,
            (2, 64) => 12,
            (0 | 1, 64) => 13,
            (0 | 1, 128) => 14,
            _ => 0,
        };
        dst.access = op.access.0;
        if let Some((kind, value)) = op.shift {
            dst.shift.type_ = kind.into();
            dst.shift.value = value;
        }
        dst.ext = op.extender.unwrap_or(0).into();
        match op.value {
            a64::OperandValue::Register(v) => {
                dst.type_ = ARM64_OP_REG;
                let name = v.name().unwrap_or("");
                dst.__bindgen_anon_1.reg = if op.vector_register
                    && name.len() > 1
                    && matches!(name.as_bytes()[0], b'd' | b'q' | b's' | b'h' | b'b')
                {
                    A64.reg(Some(&format!("v{}", &name[1..])))
                } else {
                    reg(v)
                };
            }
            a64::OperandValue::Immediate(v) => {
                dst.type_ = ARM64_OP_IMM;
                dst.__bindgen_anon_1.imm = v;
            }
            a64::OperandValue::CImmediate(v) => {
                dst.type_ = ARM64_OP_CIMM;
                dst.__bindgen_anon_1.imm = v;
            }
            a64::OperandValue::FloatingPoint(v) => {
                dst.type_ = ARM64_OP_FP;
                dst.__bindgen_anon_1.fp = v;
            }
            a64::OperandValue::Memory(v) => {
                dst.type_ = ARM64_OP_MEM;
                if v.base.is_none() && v.index.is_none() {
                    dst.type_ = ARM64_OP_IMM;
                    dst.__bindgen_anon_1.imm = v.displacement;
                    continue;
                }
                dst.__bindgen_anon_1.mem = arm64_op_mem {
                    base: v.base.map_or(0, reg),
                    index: v.index.map_or(0, reg),
                    disp: v.displacement as i32,
                };
            }
            a64::OperandValue::System { subtype, value, .. } => {
                dst.type_ = match subtype {
                    17 | 18 => {
                        let key = value as u16;
                        let mask = if subtype == 17 { 1 } else { 2 };
                        let name = if key == 0x9828 {
                            Some(if subtype == 17 {
                                "dbgdtrrx_el0"
                            } else {
                                "dbgdtrtx_el0"
                            })
                        } else if key == 0xe100 {
                            Some("ttbr0_el2")
                        } else {
                            sysregs::REGISTERS
                                .binary_search_by_key(&key, |p| p.0)
                                .ok()
                                .and_then(|k| {
                                    let (_, name, flags) = sysregs::REGISTERS[k];
                                    (flags & mask != 0).then_some(name)
                                })
                        };
                        let generic;
                        let spelling = if let Some(name) = name {
                            name
                        } else {
                            generic = format!(
                                "s{}_{}_c{}_c{}_{}",
                                key >> 14,
                                (key >> 11) & 7,
                                (key >> 7) & 15,
                                (key >> 3) & 15,
                                key & 7
                            );
                            &generic
                        };
                        if let Some((lhs, rhs)) = r.args.split_once(", ") {
                            r.args = if subtype == 17 {
                                format!("{lhs}, {spelling}")
                            } else {
                                format!("{spelling}, {rhs}")
                            };
                        }
                        if name.is_some() {
                            ARM64_OP_SYS
                        } else {
                            ARM64_OP_REG_MRS
                        }
                    }
                    29 | 30 => ARM64_OP_PSTATE,
                    22 | 24 | 25 => ARM64_OP_BARRIER,
                    26 | 27 => ARM64_OP_PREFETCH,
                    20 => ARM64_OP_SVCR,
                    _ => ARM64_OP_SYS,
                };
                dst.__bindgen_anon_1.sys = value as u32;
            }
            _ => {}
        }
    }
    if stem == "fmov" && i.operands.iter().any(|o| o.lane.is_some()) {
        for op in d.operands.iter_mut().take(usize::from(d.op_count)) {
            op.vas = 0;
        }
    }
    if matches!(stem, "lsr" | "asr" | "lsl") && d.op_count == 2 && r.args.contains(", #") {
        let width = if i.word >> 31 != 0 { 64 } else { 32 };
        let immr = (i.word >> 16) & (width - 1);
        let op = &mut d.operands[2];
        op.type_ = ARM64_OP_IMM;
        op.vector_index = -1;
        op.__bindgen_anon_1.imm = i64::from(if stem == "lsl" {
            (width - immr) % width
        } else {
            immr
        });
        d.op_count = 3;
    }
    if r.args.ends_with("#0.0") && d.op_count != 0 {
        let last = &mut d.operands[usize::from(d.op_count) - 1];
        last.type_ = ARM64_OP_FP;
        last.__bindgen_anon_1.fp = 0.0;
    }
    if matches!(stem, "dsb" | "dmb" | "isb") && r.args.starts_with('#') && d.op_count == 1 {
        d.operands[0].type_ = ARM64_OP_IMM;
    }
    if d.post_index && usize::from(d.op_count) < d.operands.len() && d.op_count > 0 {
        let last = usize::from(d.op_count) - 1;
        if d.operands[last].type_ == ARM64_OP_MEM {
            let mut mem = unsafe { d.operands[last].__bindgen_anon_1.mem };
            let offset = &mut d.operands[last + 1];
            offset.vector_index = -1;
            if mem.index == 0 {
                offset.type_ = ARM64_OP_IMM;
                offset.__bindgen_anon_1.imm = i64::from(mem.disp);
            } else {
                offset.type_ = ARM64_OP_REG;
                offset.__bindgen_anon_1.reg = mem.index;
            }
            mem.disp = 0;
            mem.index = 0;
            d.operands[last].__bindgen_anon_1.mem = mem;
            d.op_count += 1;
        }
    }
    match stem {
        "ret" | "retaa" | "retab" => r.group(3),
        "b" | "cbnz" | "cbz" | "tbz" | "tbnz" => {
            add_hash_to_target(&mut r.args);
            r.group(1);
            r.group(7);
        }
        "bl" => {
            add_hash_to_target(&mut r.args);
            r.group(2);
            r.group(7);
            r.implicit(&[], &[A64.reg(Some("lr")) as u16]);
        }
        "br" => r.group(1),
        "blr" => r.group(2),
        "svc" => r.group(4),
        _ => {}
    }
    if matches!(stem, "mov" | "movk" | "movz" | "movn") {
        for dst in &mut unsafe { &mut r.detail.__bindgen_anon_1.arm64 }.operands {
            if dst.type_ == ARM64_OP_IMM {
                dst.access = 0;
            }
        }
    }
    Some(r)
}
#[path = "x86_stable.rs"]
mod x86_stable;
fn arm_record(
    bytes: &[u8],
    pc: u64,
    mode: u32,
    endian: Endian,
    stream: &mut StreamState,
) -> Option<Record> {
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
    let i = engine.decode_next(bytes, pc, stream).ok().or_else(|| {
        if thumb {
            return None;
        }
        let b = *bytes.first_chunk::<4>()?;
        let word = if endian == Endian::Big {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        };
        // The stable A32 MOV/MVN register and immediate forms ignore Rn.
        if word >> 28 == 15
            || word & 0x0c00_0000 != 0
            || !matches!((word >> 21) & 15, 13 | 15)
            || word & 0xf0000 == 0
            || (word & 0x0200_0090 == 0x90)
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
        legacy_args.push_str(match &part[..n] {
            "r9" => "sb",
            "r10" => "sl",
            "r11" => "fp",
            "r12" => "ip",
            v => v,
        });
        legacy_args.push_str(&part[n..]);
    }
    let args = legacy_args;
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
    r.detail.writeback = has_writeback;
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
                        disp: v.displacement,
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
    Some(r)
}
pub fn decode(
    arch: u32,
    mode: u32,
    bytes: &[u8],
    pc: u64,
    stream: &mut StreamState,
    unsigned: bool,
    syntax: usize,
) -> Option<Record> {
    let endian = if mode >> 31 != 0 {
        Endian::Big
    } else {
        Endian::Little
    };
    let mut r = match arch {
        0 => arm_record(bytes, pc, mode, endian, stream),
        1 => aarch64(bytes, pc, endian, unsigned),
        3 => x86_stable::decode(bytes, pc, mode, syntax, unsigned),
        11 => crate::evm::decode(bytes, pc),
        12 => crate::mos::decode(bytes, pc, mode, syntax),
        13 => crate::wasm::decode(bytes, pc),
        14 => crate::bpf::decode(bytes, pc, mode, endian),
        15 => crate::riscv::decode(bytes, pc, mode),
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
        let table = match arch {
            1 => encodings::ARM64,
            3 => encodings::X86,
            _ => &[],
        };
        if let Some(&row) = table.get(usize::from(index)).filter(|&&v| v != 0) {
            let EncodingMeta(read, write, groups, access) = &encodings::METADATA[usize::from(row)];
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
                    op.access = access.get(k).copied().unwrap_or(0);
                }
            }
        }
    }
    if arch == 3 {
        x86_stable::finish(&mut r, mode, syntax);
    }
    Some(r)
}
