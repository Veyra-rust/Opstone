//! Big-endian SystemZ records and presentation from the pinned Capstone 5 release.
use crate::{
    tablegen::{
        self,
        legacy::{number, Raw},
    },
    Backend, DecodeError, InstructionSize,
};
use std::fmt::{self, Write};
#[path = "data/ids.rs"]
mod ids;
#[path = "data/tables.rs"]
mod tables;
use tables::{Helper, Print};
mod writer_parts;
pub use writer_parts::WriterPart;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SystemZ;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct InstructionId(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Register(pub u8);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Group(pub u8);
fn name(list: &'static [&'static str], n: usize) -> Option<&'static str> {
    list.get(n).copied().filter(|s| !s.is_empty())
}
impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        name(ids::INS, usize::from(self.0))
    }
}
impl Register {
    pub fn name(self) -> Option<&'static str> {
        name(ids::REG, usize::from(self.0))
    }
}
impl Group {
    pub fn name(self) -> Option<&'static str> {
        name(ids::GRP, usize::from(self.0))
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Length {
    Constant(u64),
    Register(Register),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Memory {
    pub base: Option<Register>,
    pub index: Option<Register>,
    pub displacement: i64,
    pub length: Option<Length>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(i64),
    Memory(Memory),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Piece {
    Text(&'static str),
    Arg(Print, usize),
}
#[derive(Debug, Eq, PartialEq)]
struct Descriptor {
    id: InstructionId,
    name: &'static [Piece],
    operands: &'static [Piece],
    reads: &'static [Register],
    writes: &'static [Register],
    groups: &'static [Group],
}
type Step = (Helper, &'static [(u8, u8, u8)]);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    pub operands: Vec<Operand>,
    pub cc: u8,
    pub registers_read: &'static [Register],
    pub registers_written: &'static [Register],
    pub groups: &'static [Group],
    raw: Vec<Raw>,
    descriptor: &'static Descriptor,
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        usize::from(self.size)
    }
}
fn sign(v: u64, n: u32) -> i64 {
    ((v << (64 - n)) as i64) >> (64 - n)
}
fn decode_fields(recipe: usize, word: u64, pc: u64) -> Option<Vec<Raw>> {
    use Helper::*;
    let mut ops = Vec::new();
    for &(helper, fields) in *tables::RECIPES.get(recipe)? {
        let v = fields.iter().fold(0, |v, &(s, n, d)| {
            v | (((word >> s) & ((1u64 << n) - 1)) << d)
        });
        let class = match helper {
            ADDR64BitRegisterClass | GR64BitRegisterClass => Some(tables::GR64),
            AR32BitRegisterClass => Some(tables::AR32),
            CR64BitRegisterClass => Some(tables::CR64),
            FP128BitRegisterClass => Some(tables::FP128),
            FP32BitRegisterClass => Some(tables::FP32),
            FP64BitRegisterClass => Some(tables::FP64),
            GR128BitRegisterClass => Some(tables::GR128),
            GR32BitRegisterClass => Some(tables::GR32),
            GRH32BitRegisterClass => Some(tables::GRH32),
            VR128BitRegisterClass => Some(tables::VR128),
            VR32BitRegisterClass => Some(tables::VR32),
            VR64BitRegisterClass => Some(tables::VR64),
            _ => None,
        };
        if let Some(class) = class {
            let r = *class.get(v as usize)?;
            if r == 0 {
                return None;
            }
            ops.push(Raw::Reg(r));
            continue;
        }
        let imm = match helper {
            U1ImmOperand | U2ImmOperand | U3ImmOperand | U4ImmOperand | U6ImmOperand
            | U8ImmOperand | U12ImmOperand | U16ImmOperand | U32ImmOperand => v as i64,
            S8ImmOperand => sign(v, 8),
            S16ImmOperand => sign(v, 16),
            S32ImmOperand => sign(v, 32),
            PC12DBLBranchOperand | PC16DBLBranchOperand | PC24DBLBranchOperand
            | PC32DBLBranchOperand | PC32DBLOperand => {
                let width = match helper {
                    PC12DBLBranchOperand => 12,
                    PC16DBLBranchOperand => 16,
                    PC24DBLBranchOperand => 24,
                    _ => 32,
                };
                pc.wrapping_add_signed(sign(v, width) * 2) as i64
            }
            _ => {
                let wide = matches!(
                    helper,
                    BDAddr32Disp20Operand | BDAddr64Disp20Operand | BDXAddr64Disp20Operand
                );
                let width = if wide { 20 } else { 12 };
                let class = if matches!(helper, BDAddr32Disp12Operand | BDAddr32Disp20Operand) {
                    tables::GR32
                } else {
                    tables::GR64
                };
                let base = ((v >> width) & 15) as usize;
                let index = (v >> (width + 4)) as usize;
                let displacement = if wide {
                    sign(((v << 12) & 0xff000) | ((v >> 8) & 0xfff), 20)
                } else {
                    (v & 0xfff) as i64
                };
                ops.push(Raw::Reg(if base == 0 { 0 } else { class[base] }));
                ops.push(Raw::Imm(displacement));
                match helper {
                    BDXAddr64Disp12Operand | BDXAddr64Disp20Operand => {
                        ops.push(Raw::Reg(if index == 0 { 0 } else { *class.get(index)? }))
                    }
                    BDLAddr64Disp12Len4Operand | BDLAddr64Disp12Len8Operand => {
                        ops.push(Raw::Imm(index as i64 + 1))
                    }
                    BDRAddr64Disp12Operand => ops.push(Raw::Reg(*class.get(index)?)),
                    BDVAddr64Disp12Operand => ops.push(Raw::Reg(*tables::VR128.get(index)?)),
                    _ => (),
                }
                continue;
            }
        };
        ops.push(Raw::Imm(imm))
    }
    Some(ops)
}
fn public(raw: u16) -> Register {
    tables::PUBLIC[usize::from(raw)]
}
fn optional_register(raw: u16) -> Option<Register> {
    (raw != 0).then(|| public(raw))
}
fn register_text(raw: u16) -> &'static str {
    tables::RAW_NAMES[usize::from(raw)]
}
#[derive(Clone, Copy)]
enum AddressExtra {
    None,
    Index(u16),
    Length(u64),
    LengthRegister(u16),
}
#[derive(Clone, Copy)]
struct Address {
    reg: u16,
    displacement: i64,
    extra: AddressExtra,
}
impl Address {
    fn operand(self) -> Operand {
        let index = match self.extra {
            AddressExtra::Index(n) => optional_register(n),
            _ => None,
        };
        let length = match self.extra {
            AddressExtra::Length(n) => Some(Length::Constant(n)),
            AddressExtra::LengthRegister(r) => Some(Length::Register(public(r))),
            _ => None,
        };
        let base = optional_register(self.reg);
        if base.is_none() && index.is_none() && length.is_none() {
            Operand::Immediate(self.displacement)
        } else {
            Operand::Memory(Memory {
                base,
                index,
                displacement: self.displacement,
                length,
            })
        }
    }
    fn write(self, w: &mut impl Write) -> fmt::Result {
        number(self.displacement, w)?;
        let extra = match self.extra {
            AddressExtra::Index(0) | AddressExtra::None => false,
            AddressExtra::Index(r) | AddressExtra::LengthRegister(r) => {
                write!(w, "(%{}", register_text(r))?;
                true
            }
            AddressExtra::Length(n) => {
                w.write_char('(')?;
                number(n as i64, w)?;
                true
            }
        };
        if self.reg != 0 {
            w.write_str(if extra { ", " } else { "(" })?;
            write!(w, "%{}", register_text(self.reg))?;
        }
        if extra || self.reg != 0 {
            w.write_char(')')?;
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
enum Argument {
    Raw(Raw),
    Address(Address),
}
impl Argument {
    fn from_raw(p: Print, i: usize, raw: &[Raw]) -> Option<Self> {
        use Print::*;
        let value = *raw.get(i)?;
        if matches!(
            p,
            BDAddrOperand | BDXAddrOperand | BDVAddrOperand | BDLAddrOperand | BDRAddrOperand
        ) {
            let extra = match p {
                BDXAddrOperand | BDVAddrOperand => AddressExtra::Index(raw.get(i + 2)?.reg()?),
                BDLAddrOperand => AddressExtra::Length(raw.get(i + 2)?.imm()? as u64),
                BDRAddrOperand => AddressExtra::LengthRegister(raw.get(i + 2)?.reg()?),
                _ => AddressExtra::None,
            };
            return Some(Self::Address(Address {
                reg: value.reg()?,
                displacement: raw.get(i + 1)?.imm()?,
                extra,
            }));
        }
        Some(Self::Raw(match p {
            S8ImmOperand => Raw::Imm(i64::from(value.imm()? as i8)),
            S16ImmOperand => Raw::Imm(i64::from(value.imm()? as i16)),
            S32ImmOperand => Raw::Imm(i64::from(value.imm()? as i32)),
            U8ImmOperand => Raw::Imm(i64::from(value.imm()? as u8)),
            U16ImmOperand => Raw::Imm(i64::from(value.imm()? as u16)),
            U32ImmOperand | U6ImmOperand => Raw::Imm(i64::from(value.imm()? as u32)),
            _ => value,
        }))
    }
    fn operand(self) -> Operand {
        match self {
            Self::Address(a) => a.operand(),
            Self::Raw(Raw::Reg(r)) => Operand::Register(public(r)),
            Self::Raw(Raw::Imm(v)) => Operand::Immediate(v),
        }
    }
    fn write(self, w: &mut impl Write) -> fmt::Result {
        match self {
            Self::Address(a) => a.write(w),
            Self::Raw(Raw::Reg(r)) => write!(w, "%{}", register_text(r)),
            Self::Raw(Raw::Imm(v)) => number(v, w),
        }
    }
}
impl Instruction {
    fn write_parts(&self, parts: &[Piece], w: &mut impl Write) -> fmt::Result {
        for part in parts {
            match *part {
                Piece::Text(s) => w.write_str(s)?,
                Piece::Arg(p, i) => Argument::from_raw(p, i, &self.raw)
                    .ok_or(fmt::Error)?
                    .write(w)?,
            }
        }
        Ok(())
    }
    pub fn write_mnemonic(&self, w: &mut impl Write) -> fmt::Result {
        self.write_parts(self.descriptor.name, w)
    }
    pub fn write_operands(&self, w: &mut impl Write) -> fmt::Result {
        self.write_parts(self.descriptor.operands, w)
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_mnemonic(f)?;
        if !self.descriptor.operands.is_empty() {
            f.write_char(' ')?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
impl Backend for SystemZ {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let (size, table): (usize, &[u8]) = match bytes.first().map(|b| b >> 6) {
            None | Some(0) => (2, include_bytes!("data/16.bin")),
            Some(1 | 2) => (4, include_bytes!("data/32.bin")),
            _ => (6, include_bytes!("data/48.bin")),
        };
        let data = bytes.get(..size).ok_or(DecodeError::Truncated {
            address,
            needed: size,
            available: bytes.len(),
        })?;
        let word = data.iter().fold(0, |w, &b| (w << 8) | u64::from(b));
        let invalid = DecodeError::Invalid { address };
        let (desc, raw) = tablegen::traverse_wide(
            table,
            word,
            |_| true,
            |id, recipe, _| {
                Some((
                    tables::DESCRIPTORS.get(usize::from(id))?.as_ref()?,
                    decode_fields(recipe, word, address)?,
                ))
            },
        )
        .ok_or(invalid)?;
        let mut operands = Vec::new();
        for piece in desc.name.iter().chain(desc.operands) {
            if let Piece::Arg(p, n) = *piece {
                operands.push(Argument::from_raw(p, n, &raw).ok_or(invalid)?.operand());
            }
        }
        Ok(Instruction {
            address,
            size: size as u8,
            id: desc.id,
            operands,
            cc: 0,
            registers_read: desc.reads,
            registers_written: desc.writes,
            groups: desc.groups,
            raw,
            descriptor: desc,
        })
    }
}
