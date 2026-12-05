//! Native x86 decoding with Intel and AT&T assembly rendering.
mod att;
pub use att::{AssemblyPart, FormattedInstruction, ImmediateStyle, Syntax};
mod encoding;
mod format;
mod ids;
mod operands;
mod prefix;
mod tables;
use crate::{Access, Backend, DecodeError, Flow, InstructionSize};
pub use ids::{InstructionId, Register};
use operands::Reader;
use std::borrow::Cow;
use tables::{printer as p, Layout};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    X16,
    X32,
    X64,
}
impl Mode {
    fn bits(self) -> u16 {
        match self {
            Self::X16 => 16,
            Self::X32 => 32,
            Self::X64 => 64,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct X86 {
    pub mode: Mode,
}
impl X86 {
    pub fn new(mode: Mode) -> Self {
        Self { mode }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Memory {
    pub base: Option<Register>,
    pub index: Option<Register>,
    pub scale: u8,
    pub displacement: i64,
    pub segment: Option<Register>,
}
impl Default for Memory {
    fn default() -> Self {
        Self {
            base: None,
            index: None,
            scale: 1,
            displacement: 0,
            segment: None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperandValue {
    Register(Register),
    Immediate(i64),
    Memory(Memory),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Operand {
    pub value: OperandValue,
    pub width: u16,
    pub access: Access,
    /// Broadcast element count reported by the instruction table. Some forms
    /// have a printed broadcast decorator and leave this field empty.
    pub broadcast: Option<u8>,
    /// The EVEX zeroing decorator is attached to this explicit opmask operand.
    pub zero_masking: bool,
}

/// EVEX embedded rounding control with the public reference discriminants.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundingMode {
    ToNearest = 1,
    Down = 2,
    Up = 3,
    TowardZero = 4,
}
impl RoundingMode {
    fn from_control(bits: i64) -> Self {
        [Self::ToNearest, Self::Down, Self::Up, Self::TowardZero][(bits & 3) as usize]
    }
    fn decorator(self) -> &'static str {
        match self {
            Self::ToNearest => "{rn-sae}",
            Self::Down => "{rd-sae}",
            Self::Up => "{ru-sae}",
            Self::TowardZero => "{rz-sae}",
        }
    }
}
/// Byte offsets and x86 encoding detail. Offsets and sizes are in bytes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EncodingInfo {
    /// Normalized lock/repeat, segment, operand-size and address-size groups.
    pub prefix: [u8; 4],
    /// Reference opcode representation. VEX/XOP/EVEX store the vector prefix.
    pub opcode: [u8; 4],
    pub rex: u8,
    pub modrm: u8,
    pub sib: u8,
    pub sib_index: Option<Register>,
    pub sib_base: Option<Register>,
    pub sib_scale: u8,
    pub displacement: i64,
    pub modrm_offset: u8,
    pub disp_offset: u8,
    pub disp_size: u8,
    pub imm_offset: u8,
    pub imm_size: u8,
    /// Capstone EFLAGS effects, or the x87 status effects for an FPU opcode.
    pub flags: u64,
    pub avx_cc: u8,
    pub xop_cc: u8,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    pub operands: Vec<Operand>,
    pub registers_read: Vec<Register>,
    pub registers_written: Vec<Register>,
    pub flow: Flow,
    pub target: Option<u64>,
    pub updates_flags: bool,
    /// Effective data address width, including the legacy address-size override.
    pub address_size: u16,
    /// True for a decoded LOCK prefix.
    pub locked: bool,
    pub encoding: EncodingInfo,
    raw_opcode: u16,
    name: Cow<'static, str>,
    layout: Layout,
    att: Layout,
    implicit_read: u8,
    implicit_written: u8,
    mode: Mode,
    /// Explicit embedded rounding mode, when the instruction supplies one.
    pub rounding: Option<RoundingMode>,
    /// Suppress-all-exceptions control, including standalone SAE without rounding.
    pub suppress_all_exceptions: bool,
}
impl Instruction {
    pub fn size(&self) -> usize {
        usize::from(self.size)
    }

    /// Internal opcode in the pinned revision's generated instruction table.
    pub fn raw_opcode(&self) -> u16 {
        self.raw_opcode
    }

    /// Immediate width specified by the opcode table, before the printer
    /// infers a size from the destination or the encoding.
    pub fn immediate_width(&self) -> Option<u16> {
        let width = tables::immediate_width(self.raw_opcode);
        (width > 0).then_some(width)
    }

    pub fn mnemonic(&self) -> &str {
        &self.name
    }
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        self.size.into()
    }
}
fn mask(n: i64, bits: u16) -> i64 {
    if bits == 0 || bits >= 64 {
        n
    } else {
        n & ((1i64 << bits) - 1)
    }
}

fn mem_width(p: u8, first: u16, id: InstructionId, mode: Mode) -> u16 {
    match p {
        p::i8mem | p::SrcIdx8 | p::DstIdx8 | p::MemOffs8 => 8,
        p::i16mem | p::SrcIdx16 | p::DstIdx16 | p::MemOffs16 => 16,
        p::f32mem if matches!(id, InstructionId::FLDENV | InstructionId::FNSTENV) => {
            if mode == Mode::X16 {
                112
            } else {
                224
            }
        }
        p::f32mem | p::i32mem | p::SrcIdx32 | p::DstIdx32 | p::MemOffs32 => 32,
        p::f64mem | p::i64mem | p::SrcIdx64 | p::DstIdx64 | p::MemOffs64 => 64,
        p::f80mem => 80,
        p::f128mem | p::i128mem => 128,
        p::f256mem | p::i256mem => 256,
        p::f512mem | p::i512mem => 512,
        p::opaquemem
            if matches!(
                id,
                InstructionId::LCALL
                    | InstructionId::LJMP
                    | InstructionId::SGDT
                    | InstructionId::SIDT
                    | InstructionId::LGDT
                    | InstructionId::LIDT
            ) =>
        {
            if mode == Mode::X16 && !matches!(id, InstructionId::LCALL | InstructionId::LJMP) {
                48
            } else {
                mode.bits() + 16
            }
        }
        p::opaquemem if id == InstructionId::JMP && mode == Mode::X32 => 48,
        p::anymem => match id {
            InstructionId::LEA => first,
            InstructionId::BNDCL
            | InstructionId::BNDCN
            | InstructionId::BNDCU
            | InstructionId::BNDLDX
            | InstructionId::BNDSTX => 128,
            _ => 0,
        },
        _ => mode.bits(),
    }
}
fn push_reg(list: &mut Vec<Register>, r: Register) {
    if !list.contains(&r) {
        list.push(r)
    }
}
fn implicit(
    bytes: &[u8],
    e: &encoding::Encoding,
    mode: Mode,
    rec: &tables::Record,
) -> Vec<Register> {
    use Register as R;
    let name = rec.layout.mnemonic();
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| {
            let reg = R(u16::from_le_bytes([b[0], b[1]]));
            match reg {
                R::RAX | R::RCX | R::RDX
                    if mode != Mode::X64 && matches!(name, "rdtsc" | "rdtscp") =>
                {
                    match reg {
                        R::RAX => R::EAX,
                        R::RCX => R::ECX,
                        _ => R::EDX,
                    }
                }
                R::ECX if name.starts_with("loop") => match e.addr_bits {
                    64 => R::RCX,
                    16 => R::CX,
                    _ => reg,
                },
                R::SP | R::IP if mode == Mode::X64 && name == "retf" => {
                    if reg == R::SP {
                        R::RSP
                    } else {
                        R::RIP
                    }
                }
                R::EIP
                    if mode == Mode::X16
                        && (matches!(rec.flow, Flow::Conditional | Flow::Jump)
                            || matches!(name, "sysenter" | "sysexit")) =>
                {
                    R::IP
                }
                R::ECX | R::EDX if mode == Mode::X16 && name == "sysexit" => {
                    if reg == R::ECX {
                        R::CX
                    } else {
                        R::DX
                    }
                }
                R::ESI | R::EDI
                    if mode == Mode::X16
                        && e.map == 0
                        && matches!(e.opcode,0x6c..=0x6f | 0xa4..=0xa7 | 0xaa..=0xaf) =>
                {
                    if reg == R::ESI {
                        R::SI
                    } else {
                        R::DI
                    }
                }
                R::ESP | R::EBP
                    if mode == Mode::X16
                        && matches!(name, "enter" | "leave" | "sysenter" | "sysexit") =>
                {
                    if reg == R::ESP {
                        R::SP
                    } else {
                        R::BP
                    }
                }
                R::EIP
                    if mode == Mode::X64
                        && (matches!(rec.flow, Flow::Conditional | Flow::Jump)
                            || matches!(name, "sysenter" | "sysexit" | "retf")) =>
                {
                    R::RIP
                }
                R::ECX | R::EDX if name == "sysexit" && mode == Mode::X64 => {
                    if reg == R::ECX {
                        R::RCX
                    } else {
                        R::RDX
                    }
                }
                R::ESI | R::EDI
                    if mode == Mode::X64
                        && matches!(e.map, 0)
                        && matches!(e.opcode,0x6c..=0x6f|0xa4..=0xa7|0xaa..=0xaf) =>
                {
                    if reg == R::ESI {
                        R::RSI
                    } else {
                        R::RDI
                    }
                }
                R::EBP | R::ESP
                    if mode == Mode::X64
                        && matches!(name, "leave" | "enter" | "sysenter" | "sysexit" | "retf") =>
                {
                    if reg == R::EBP {
                        R::RBP
                    } else {
                        R::RSP
                    }
                }
                _ => reg,
            }
        })
        .collect()
}
impl Backend for X86 {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        self.decode_version::<false>(bytes, address, true)
    }
}
impl X86 {
    /// Decode the historical encoding choices needed by the 5.0.9 C adapter.
    #[cfg(feature = "capstone5")]
    #[doc(hidden)]
    pub fn decode_capstone5(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        self.decode_version::<true>(bytes, address, true)
    }

    /// Decode with the effective register mode and the literal 5.0.9 C mode mask.
    #[cfg(feature = "capstone5")]
    #[doc(hidden)]
    pub fn decode_capstone5_mask(
        &self,
        bytes: &[u8],
        address: u64,
        mode_mask: u32,
    ) -> Result<Instruction, DecodeError> {
        self.decode_version::<true>(bytes, address, matches!(mode_mask, 2 | 4 | 8))
    }

    fn decode_version<const STABLE: bool>(
        &self,
        bytes: &[u8],
        address: u64,
        single_mode: bool,
    ) -> Result<Instruction, DecodeError> {
        let mode = self.mode;
        let e = encoding::identify::<STABLE>(bytes, address, mode)?;
        let mut raw_opcode = e.uid;
        let mut rec = tables::record(e.uid);
        let mut input = Reader::new(bytes, address, &e);
        let slots = operands::slots(&mut input, &e, mode, &rec)?;
        let mut name = Cow::Borrowed(rec.layout.mnemonic());
        let mut id = rec.id;
        let (mut avx_cc, mut xop_cc) = (0, 0);
        if let Some((stem, marker)) = name.split_once('@') {
            let (call, suffix) = marker.split_once('@').expect("generated predicate marker");
            let (printer, n) = call
                .trim_end_matches(')')
                .split_once('(')
                .expect("generated predicate call");
            let idx: usize = n.parse().expect("generated predicate slot");
            let Some(OperandValue::Immediate(v)) = slots.get(idx) else {
                return Err(input.invalid());
            };
            let predicate = *v as u8;
            let alternate = rec.recipe.as_chunks::<2>().0.iter().any(|p| match p[1] {
                tables::ty::IMM3 => predicate >= 8,
                tables::ty::IMM5 => predicate >= 32,
                tables::ty::AVX512ICC => predicate >= 8 || predicate & 3 == 3,
                _ => false,
            });
            let uid = if alternate {
                tables::alternate(e.uid)
            } else {
                0
            };
            if uid != 0 {
                raw_opcode = uid;
                rec = tables::record(uid);
                name = Cow::Borrowed(rec.layout.mnemonic());
                id = rec.id;
            } else {
                let pred = if printer == "XOPCC" {
                    xop_cc = (predicate & 7) + 1;
                    ["lt", "le", "gt", "ge", "eq", "neq", "false", "true"]
                        [usize::from(predicate & 7)]
                } else {
                    let imm = predicate & 31;
                    avx_cc = imm + 1;
                    if id != InstructionId::VCMP {
                        id = InstructionId(id.0 + u16::from(imm) + 1);
                    }
                    [
                        "eq", "lt", "le", "unord", "neq", "nlt", "nle", "ord", "eq_uq", "nge",
                        "ngt", "false", "neq_oq", "ge", "gt", "true", "eq_os", "lt_oq", "le_oq",
                        "unord_s", "neq_us", "nlt_uq", "nle_uq", "ord_s", "eq_us", "nge_uq",
                        "ngt_uq", "false_os", "neq_os", "ge_oq", "gt_oq", "true_us",
                    ][usize::from(imm)]
                };
                name = Cow::Owned(format!("{stem}{pred}{suffix}"));
            }
        }
        let default_imm_width = match mode {
            Mode::X16 | Mode::X32 => e.op_bits,
            Mode::X64 if e.op_bits == 16 || e.rex & 8 != 0 => 32,
            Mode::X64 => 64,
        };
        let unsupported = || DecodeError::Unsupported {
            address,
            opcode: rec.id.name().unwrap_or("x86"),
        };
        if rec.id.0 == 0 || name.is_empty() || name.contains('@') {
            return Err(unsupported());
        }
        let mut insn = Instruction {
            address,
            size: input.pos as u8,
            id,
            operands: Vec::new(),
            registers_read: implicit(rec.read, &e, mode, &rec),
            registers_written: implicit(rec.write, &e, mode, &rec),
            flow: rec.flow,
            target: None,
            updates_flags: false,
            address_size: e.addr_bits,
            locked: e.lock,
            raw_opcode,
            encoding: EncodingInfo {
                flags: rec.flags,
                avx_cc,
                xop_cc,
                ..input.encoding
            },
            name,
            layout: rec.layout,
            att: rec.att,
            implicit_read: 0,
            implicit_written: 0,
            mode,
            rounding: None,
            suppress_all_exceptions: false,
        };
        for (p, n) in rec.layout.ops() {
            use OperandValue::*;
            let slot = match p {
                p::Reg => Register(self::Register(n)),
                p::ImplicitSt0 => Register(self::Register::ST0),
                p::One | p::ImplicitOne => Immediate(1),
                p::Broadcast => {
                    insn.operands.last_mut().ok_or_else(unsupported)?.broadcast = Some(n as u8);
                    continue;
                }
                p::ZeroMask => {
                    insn.operands
                        .last_mut()
                        .ok_or_else(unsupported)?
                        .zero_masking = true;
                    continue;
                }
                p::Sae => {
                    insn.suppress_all_exceptions = true;
                    continue;
                }
                p::RoundingControl => {
                    let Some(Immediate(bits)) = slots.get(usize::from(n)) else {
                        return Err(unsupported());
                    };
                    insn.rounding = Some(RoundingMode::from_control(*bits));
                    insn.suppress_all_exceptions = true;
                    continue;
                }
                p::Lit | p::TextXmm => continue,
                _ => *slots.get(usize::from(n)).ok_or_else(unsupported)?,
            };
            let first = insn.operands.first().map_or(0, |op| op.width);
            let access = Access(
                ((rec
                    .access
                    .checked_shr(insn.operands.len() as u32 * 2)
                    .unwrap_or(0))
                    & 3) as u8,
            );
            let (value, width) = match slot {
                Register(r) => (
                    Register(r),
                    tables::width(r, if single_mode { mode } else { Mode::X32 }),
                ),
                Memory(mut m) => {
                    let mut width = mem_width(p, first, rec.id, mode);
                    if STABLE && !single_mode {
                        // These 5.0.9 printers switch on the entire handle mode.
                        if matches!(p, p::DstIdx8 | p::DstIdx16 | p::DstIdx32 | p::DstIdx64) {
                            m.segment = Some(self::Register::ES);
                        }
                        if p == p::opaquemem
                            || (p == p::f32mem
                                && matches!(rec.id, InstructionId::FLDENV | InstructionId::FNSTENV))
                        {
                            width = 0;
                        }
                    }
                    (Memory(m), width)
                }
                Immediate(v) if p == p::PCRelImm => {
                    let target = mask(
                        address
                            .wrapping_add(input.pos as u64)
                            .wrapping_add_signed(v) as i64,
                        if mode == Mode::X64 && single_mode {
                            64
                        } else {
                            32
                        },
                    );
                    insn.target = Some(target as u64);
                    (
                        Immediate(target),
                        if rec.imm_bits != 0 {
                            rec.imm_bits
                        } else {
                            default_imm_width
                        },
                    )
                }
                Immediate(mut v) => {
                    let far = matches!(rec.id, InstructionId::LJMP | InstructionId::LCALL);
                    let width = if far {
                        if first == 0 {
                            v &= 0xffff;
                            16
                        } else {
                            insn.target = Some(v as u64);
                            default_imm_width
                        }
                    } else if p == p::ImplicitOne {
                        0
                    } else if p == p::U8Imm {
                        8
                    } else if rec.imm_bits > 0 {
                        rec.imm_bits
                    } else if first > 0 {
                        first
                    } else {
                        default_imm_width
                    };
                    if matches!(p, p::U8Imm)
                        || rec.imm_bits == 8
                        || matches!(
                            rec.id,
                            InstructionId::IN | InstructionId::OUT | InstructionId::INT
                        )
                    {
                        v &= 255
                    }
                    if matches!(
                        rec.id,
                        InstructionId::OR | InstructionId::XOR | InstructionId::AND
                    ) {
                        v = mask(v, width)
                    }
                    if matches!(rec.id, InstructionId::RET | InstructionId::RETF) {
                        v &= 65535
                    }
                    (Immediate(v), width)
                }
            };
            insn.operands.push(Operand {
                broadcast: None,
                zero_masking: false,
                value,
                width,
                access: if p == p::ImplicitOne {
                    Access(1)
                } else {
                    access
                },
            });
        }
        prefix::apply(&mut insn, &e, rec.id);
        insn.implicit_read = insn.registers_read.len() as u8;
        insn.implicit_written = insn.registers_written.len() as u8;
        add_operand_access(
            &insn.operands,
            &mut insn.registers_read,
            &mut insn.registers_written,
        );
        insn.updates_flags = insn.registers_written.contains(&Register::EFLAGS);
        Ok(insn)
    }
}

fn add_operand_access(operands: &[Operand], read: &mut Vec<Register>, written: &mut Vec<Register>) {
    for op in operands {
        match op.value {
            OperandValue::Register(r) => {
                if op.access.0 & 1 != 0 {
                    push_reg(read, r)
                }
                if op.access.0 & 2 != 0 {
                    push_reg(written, r)
                }
            }
            OperandValue::Memory(m) => {
                if let Some(s) = m.segment {
                    read.push(s)
                }
                for r in [m.base, m.index].into_iter().flatten() {
                    push_reg(read, r)
                }
            }
            _ => (),
        }
    }
}
