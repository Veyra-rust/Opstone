//! RV32/RV64 IMAFD with optional compressed instructions, as decoded by Capstone 5.0.9.
use crate::{tablegen, Backend, DecodeError, InstructionSize};
use std::fmt;
mod data {
    pub(super) mod ids;
    pub(super) mod recipes;
    pub(super) mod writer;
}
mod operands;
use operands::{Helper, Step};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Rv32,
    Rv64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RiscV {
    pub mode: Mode,
    pub compressed: bool,
}
impl RiscV {
    pub const fn new(mode: Mode, compressed: bool) -> Self {
        Self { mode, compressed }
    }
    fn feature(self, idx: u32) -> bool {
        let wide = self.mode == Mode::Rv64;
        match idx {
            0 | 1 => self.compressed,
            2 => self.compressed && wide,
            3 | 7 | 9..=11 => wide,
            4..=6 | 8 => true,
            12 | 13 => self.compressed && !wide,
            _ => false,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Register(pub u8);
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct InstructionId(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Group(pub u8);
fn name(xs: &[&'static str], idx: usize) -> Option<&'static str> {
    xs.get(idx).copied().filter(|s| !s.is_empty())
}
impl Register {
    pub fn name(self) -> Option<&'static str> {
        name(data::ids::REG, self.0.into())
    }
}
impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        name(data::ids::INS, self.0.into())
    }
}
impl Group {
    pub fn name(self) -> Option<&'static str> {
        name(data::ids::GRP, self.0.into())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(i64),
    Memory { base: Register, displacement: i64 },
}

#[derive(Debug, PartialEq, Eq)]
enum Piece {
    Operand(u8),
    Csr(u8),
    Fence(u8),
    Rounding(u8),
    Text(&'static str),
}
#[derive(Debug, PartialEq, Eq)]
struct Layout {
    mnemonic: &'static str,
    pieces: &'static [Piece],
}
enum Cond {
    Count(usize),
    IsReg(usize),
    IsImm(usize),
    Reg(usize, u8),
    Imm(usize, i64),
    SameReg(usize, usize),
    Gpr(usize),
    Fpr32(usize),
    Fpr64(usize),
}
impl Cond {
    fn matches(&self, ops: &[Operand]) -> bool {
        use Operand::*;
        match *self {
            Self::Count(n) => ops.len() == n,
            Self::IsReg(i) => matches!(ops.get(i), Some(Register(_))),
            Self::IsImm(i) => matches!(ops.get(i), Some(Immediate(_))),
            Self::Reg(i, r) => ops.get(i) == Some(&Register(self::Register(r))),
            Self::Imm(i, n) => ops.get(i) == Some(&Immediate(n)),
            Self::SameReg(i, j) => {
                matches!(ops.get(i), Some(Register(_))) && ops.get(i) == ops.get(j)
            }
            Self::Gpr(i) => matches!(ops.get(i),Some(Register(r))if (1..=32).contains(&r.0)),
            Self::Fpr32(i) => matches!(ops.get(i),Some(Register(r))if r.0>=33&&r.0%2==1),
            Self::Fpr64(i) => matches!(ops.get(i),Some(Register(r))if r.0>=34&&r.0%2==0),
        }
    }
}
struct Alias {
    conditions: &'static [Cond],
    layout: Layout,
}
struct Descriptor {
    id: u16,
    read: &'static [u8],
    write: &'static [u8],
    groups: &'static [u8],
    layout: Layout,
    aliases: &'static [Alias],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PrintedImmediate {
    Integer(i64),
    Csr(u16),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    /// Public operands of the selected alias, with regular 32-bit memory operands folded.
    pub operands: Vec<Operand>,
    pub need_effective_addr: bool,
    raw: Vec<Operand>,
    layout: &'static Layout,
    read: &'static [u8],
    write: &'static [u8],
    groups: &'static [u8],
}
impl Instruction {
    pub fn mnemonic(&self) -> &'static str {
        self.layout.mnemonic
    }
    /// All operands passed from the decoder to the alias and formatting machinery.
    pub fn encoded_operands(&self) -> &[Operand] {
        &self.raw
    }
    pub fn implicit_reads(&self) -> impl Iterator<Item = Register> + '_ {
        self.read.iter().copied().map(Register)
    }
    pub fn implicit_writes(&self) -> impl Iterator<Item = Register> + '_ {
        self.write.iter().copied().map(Register)
    }
    pub fn groups(&self) -> impl Iterator<Item = Group> + '_ {
        self.groups.iter().copied().map(Group)
    }
    /// Direct control-flow destination from an encoded PC-relative displacement.
    pub fn branch_target(&self) -> Option<u64> {
        use InstructionId as I;
        if !matches!(
            self.id,
            I::BEQ
                | I::BNE
                | I::BLT
                | I::BGE
                | I::BLTU
                | I::BGEU
                | I::JAL
                | I::C_J
                | I::C_JAL
                | I::C_BEQZ
                | I::C_BNEZ
        ) {
            return None;
        }
        match self.raw.last() {
            Some(Operand::Immediate(off)) => Some(self.address.wrapping_add_signed(*off)),
            _ => None,
        }
    }
    pub fn write_operands(&self, w: &mut impl fmt::Write) -> fmt::Result {
        self.write_operands_with(w, |w, n| match n {
            PrintedImmediate::Csr(v) => write!(w, "{v}"),
            PrintedImmediate::Integer(v) if v.unsigned_abs() <= 9 => write!(w, "{v}"),
            PrintedImmediate::Integer(v) if v < 0 => write!(w, "-0x{:x}", v.unsigned_abs()),
            PrintedImmediate::Integer(v) => write!(w, "{v:#x}"),
        })
    }
    /// Render the normal layout with caller-supplied integer and CSR formatting.
    pub fn write_operands_with<W: fmt::Write>(
        &self,
        w: &mut W,
        mut number: impl FnMut(&mut W, PrintedImmediate) -> fmt::Result,
    ) -> fmt::Result {
        let imm = |idx: u8| match self.raw.get(usize::from(idx)) {
            Some(Operand::Immediate(v)) => Ok(*v),
            _ => Err(fmt::Error),
        };
        for p in self.layout.pieces {
            match *p {
                Piece::Text(s) => w.write_str(s)?,
                Piece::Operand(idx) => match self.raw.get(usize::from(idx)) {
                    Some(Operand::Register(r)) => w.write_str(r.name().ok_or(fmt::Error)?)?,
                    Some(Operand::Immediate(v)) => number(w, PrintedImmediate::Integer(*v))?,
                    _ => return Err(fmt::Error),
                },
                Piece::Csr(idx) => {
                    let n = imm(idx)? as u16;
                    if let Ok(j) = data::writer::CSR.binary_search_by_key(&n, |r| r.0) {
                        w.write_str(data::writer::CSR[j].1)?;
                    } else {
                        number(w, PrintedImmediate::Csr(n))?;
                    }
                }
                Piece::Fence(idx) => {
                    let mask = imm(idx)?;
                    if mask == 0 {
                        w.write_str("unknown")?;
                    }
                    for (bit, c) in [(8, 'i'), (4, 'o'), (2, 'r'), (1, 'w')] {
                        if mask & bit != 0 {
                            w.write_char(c)?;
                        }
                    }
                }
                Piece::Rounding(idx) => w.write_str(match imm(idx)? {
                    0 => "rne",
                    1 => "rtz",
                    2 => "rdn",
                    3 => "rup",
                    4 => "rmm",
                    7 => "dyn",
                    _ => return Err(fmt::Error),
                })?,
            }
        }
        Ok(())
    }
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        usize::from(self.size)
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic())?;
        if !self.layout.pieces.is_empty() {
            f.write_str(" ")?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
impl Backend for RiscV {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let truncated = |needed| DecodeError::Truncated {
            address,
            needed,
            available: bytes.len(),
        };
        let first = *bytes.first().ok_or_else(|| truncated(2))?;
        let size = if first & 3 == 3 { 4 } else { 2 };
        let word = if size == 4 {
            u32::from_le_bytes(*bytes.first_chunk().ok_or_else(|| truncated(4))?)
        } else {
            u32::from(u16::from_le_bytes(
                *bytes.first_chunk().ok_or_else(|| truncated(2))?,
            ))
        };
        let lookup = |table: &[u8]| {
            tablegen::traverse(
                table,
                word,
                |i| self.feature(i),
                |opcode, recipe, soft| {
                    if soft {
                        return None;
                    }
                    let desc = data::writer::DESCRIPTORS
                        .get(usize::from(opcode))?
                        .as_ref()?;
                    let id = InstructionId(desc.id);
                    Some((desc, id, operands::decode(word, id, recipe)?))
                },
            )
        };
        let decoded = if size == 4 {
            lookup(include_bytes!("data/RV32.bin"))
        } else {
            let short = if self.mode == Mode::Rv32 {
                lookup(include_bytes!("data/RVRISCV32Only_16.bin"))
            } else {
                None
            };
            short.or_else(|| lookup(include_bytes!("data/RV16.bin")))
        };
        let invalid = || DecodeError::Invalid { address };
        let (desc, id, raw) = decoded.ok_or_else(invalid)?;
        let layout = desc
            .aliases
            .iter()
            .find(|a| a.conditions.iter().all(|p| p.matches(&raw)))
            .map_or(&desc.layout, |a| &a.layout);
        let mut operands = Vec::with_capacity(raw.len());
        for p in layout.pieces {
            if let Piece::Operand(idx) = p {
                operands.push(*raw.get(usize::from(*idx)).ok_or_else(invalid)?);
            }
        }
        let need_effective_addr = size == 4 && matches!(word & 0x7f, 0x03 | 0x07 | 0x23 | 0x27);
        if need_effective_addr {
            let [Operand::Register(first), Operand::Immediate(displacement), Operand::Register(base)] =
                operands.as_slice()
            else {
                return Err(invalid());
            };
            let pair = [
                Operand::Register(*first),
                Operand::Memory {
                    base: *base,
                    displacement: *displacement,
                },
            ];
            operands.clear();
            operands.extend(pair);
        }
        Ok(Instruction {
            address,
            size,
            id,
            operands,
            need_effective_addr,
            raw,
            layout,
            read: desc.read,
            write: desc.write,
            groups: desc.groups,
        })
    }
}
