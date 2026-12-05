//! Infineon TriCore 1.1 through 1.6.2, using the stable 5.0.9 instruction IDs.
use crate::{tablegen, Backend, DecodeError, InstructionSize};
use std::fmt;

#[rustfmt::skip]
mod data;

/// The common table also describes the release's zero and combined-profile modes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Profile {
    Common = 0,
    Tc110 = 2,
    Tc120 = 4,
    Tc130 = 8,
    Tc131 = 16,
    Tc160 = 32,
    Tc161 = 64,
    Tc162 = 128,
}
impl Profile {
    pub fn from_mode(bits: u32) -> Self {
        match bits {
            2 => Self::Tc110,
            4 => Self::Tc120,
            8 => Self::Tc130,
            16 => Self::Tc131,
            32 => Self::Tc160,
            64 => Self::Tc161,
            128 => Self::Tc162,
            _ => Self::Common,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TriCore(pub Profile);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Register(pub u8);
impl Register {
    pub fn name(self) -> Option<&'static str> {
        data::REG
            .get(usize::from(self.0))
            .copied()
            .filter(|s| !s.is_empty())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstructionId(pub u16);
impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        data::INS
            .get(usize::from(self.0))
            .copied()
            .filter(|s| !s.is_empty())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperandValue {
    Register(Register),
    Immediate(i32),
    Memory { base: Register, displacement: i32 },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Operand {
    pub value: OperandValue,
    pub access: u8,
}
struct Field(u8, u32, &'static [(u8, u8, u8)]);
#[derive(Debug, Clone, Copy)]
enum Transform {
    Plain,
    Sext(u8),
    Zext(u8, u8),
    Off18,
    OExt4,
    Disp(u8, u8),
}
#[derive(Debug, Clone, Copy)]
enum Piece {
    Text(&'static str),
    Value(u8, Transform),
}
struct Descriptor {
    id: u16,
    mnemonic: &'static str,
    fields: &'static [Field],
    pieces: &'static [Piece],
    merge: bool,
    reads: &'static [u8],
    writes: &'static [u8],
    groups: &'static [u8],
    access: &'static [u8],
}
#[derive(Clone, Copy, Debug)]
enum Value {
    Reg(Register),
    Number(i64, bool),
}
#[derive(Clone, Debug)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    pub groups: &'static [u8],
    pub operands: Vec<Operand>,
    /// The stable detail arrays can contain duplicate entries, including explicit registers.
    pub registers_read: Vec<u16>,
    pub registers_written: Vec<u16>,
    pub updates_flags: bool,
    mnemonic: &'static str,
    layout: &'static [Piece],
    values: [Option<Value>; 8],
}
fn unsigned_value(raw: u32, kind: Transform, address: u64) -> Value {
    let sign = |v: u32, n: u8| {
        let bit = 1u32 << (u32::from(n).max(32 - v.leading_zeros()) - 1);
        (v ^ bit).wrapping_sub(bit)
    };
    let pc = address as u32;
    let (val, hash) = match kind {
        Transform::Plain => (i64::from(raw), true),
        Transform::Sext(n) => (i64::from(sign(raw, n) as i32), true),
        Transform::Zext(n, scale) => (i64::from((raw & ((2 << n) - 1)) * u32::from(scale)), true),
        Transform::Off18 => (i64::from(((raw & 0x3c000) << 14) | (raw & 0x3fff)), true),
        Transform::OExt4 => (i64::from(pc.wrapping_add(0xffffffe0 | (raw << 1))), false),
        Transform::Disp(width, kind) => {
            let target = match kind {
                1 => pc.wrapping_add(sign(raw << 1, width)),
                2 => (raw & 0xfffff) << 1,
                3 => pc.wrapping_add(sign(raw, width) << 1),
                4 => pc.wrapping_add(raw << 1),
                5 => pc.wrapping_add((raw + 16) << 1),
                6 => pc.wrapping_add(0xffffffe0 | (raw << 1)),
                _ => raw,
            };
            (i64::from(target), true)
        }
    };
    Value::Number(val, hash)
}

impl Descriptor {
    fn lower(&self, word: u32, address: u64, size: u8) -> Instruction {
        let mut out = Instruction {
            address,
            size,
            id: InstructionId(self.id),
            groups: self.groups,
            operands: Vec::with_capacity(self.fields.len()),
            registers_read: self.reads.iter().copied().map(u16::from).collect(),
            registers_written: self.writes.iter().copied().map(u16::from).collect(),
            updates_flags: self.writes.contains(&4),
            mnemonic: self.mnemonic,
            layout: self.pieces,
            values: [None; 8],
        };
        for piece in self.pieces {
            let Piece::Value(idx, kind) = *piece else {
                continue;
            };
            let Some(Field(class, base, segments)) = self.fields.get(usize::from(idx)) else {
                continue;
            };
            let raw = segments.iter().fold(*base, |v, &(start, width, dest)| {
                v ^ (((word >> start) & ((1 << width) - 1)) << dest)
            });
            let val = if *class == 0 {
                unsigned_value(raw, kind, address)
            } else {
                Value::Reg(Register(
                    data::CLASSES[usize::from(*class) - 1][raw as usize],
                ))
            };
            out.values[usize::from(idx)] = Some(val);
            let value = match val {
                Value::Reg(r) => OperandValue::Register(r),
                Value::Number(n, _) => {
                    if self.merge {
                        if let Some(Operand {
                            value: reg @ OperandValue::Register(_),
                            ..
                        }) = out.operands.last_mut()
                        {
                            let OperandValue::Register(base) = *reg else {
                                unreachable!()
                            };
                            *reg = OperandValue::Memory {
                                base,
                                displacement: n as i32,
                            };
                            continue;
                        }
                    }
                    OperandValue::Immediate(n as i32)
                }
            };
            out.operands.push(Operand { value, access: 0 });
        }
        for (op, &flags) in out.operands.iter_mut().zip(self.access) {
            op.access = flags & 3;
            if flags & 4 != 0 {
                let reg = match op.value {
                    OperandValue::Register(r) | OperandValue::Memory { base: r, .. } => {
                        u16::from(r.0)
                    }
                    OperandValue::Immediate(n) => n as u16,
                };
                if flags & 1 != 0 {
                    out.registers_read.push(reg);
                }
                if flags & 2 != 0 {
                    out.registers_written.push(reg);
                }
            }
        }
        out
    }
}
/// Typed fragments used by the stable assembly printer.
#[doc(hidden)]
pub enum WriterPart {
    Literal(&'static str),
    Signed32(i32),
    Signed64(i64),
    Unsigned32 { value: u32, hash: bool },
}
impl Instruction {
    #[doc(hidden)]
    pub fn visit_writer(&self, mut visit: impl FnMut(WriterPart)) {
        for &piece in self.layout {
            match piece {
                Piece::Text(s) => visit(WriterPart::Literal(s)),
                Piece::Value(idx, kind) => match self.values[usize::from(idx)] {
                    Some(Value::Reg(r)) => visit(WriterPart::Literal(r.name().unwrap_or(""))),
                    Some(Value::Number(n, hash)) => visit(match kind {
                        Transform::Sext(_) => WriterPart::Signed32(n as i32),
                        Transform::Plain | Transform::Zext(..) => WriterPart::Signed64(n),
                        _ => WriterPart::Unsigned32 {
                            value: n as u32,
                            hash,
                        },
                    }),
                    None => {}
                },
            }
        }
    }
    pub fn mnemonic(&self) -> &'static str {
        self.mnemonic
    }
    pub fn write_operands(&self, f: &mut impl fmt::Write) -> fmt::Result {
        for &piece in self.layout {
            match piece {
                Piece::Text(s) => f.write_str(s)?,
                Piece::Value(i, _) => match self.values[usize::from(i)] {
                    Some(Value::Reg(r)) => f.write_str(r.name().unwrap_or(""))?,
                    Some(Value::Number(n, hash)) => {
                        if hash {
                            f.write_char('#')?
                        }
                        if n < 0 {
                            f.write_char('-')?
                        }
                        let mag = n.unsigned_abs();
                        if mag > 9 {
                            write!(f, "{mag:#x}")?
                        } else {
                            write!(f, "{mag}")?
                        }
                    }
                    None => {}
                },
            }
        }
        Ok(())
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic)?;
        if !self.layout.is_empty() {
            f.write_str(" ")?;
        }
        self.write_operands(f)
    }
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        usize::from(self.size)
    }
}
impl Backend for TriCore {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let size = if bytes.first().is_some_and(|b| b & 1 != 0) {
            4
        } else {
            2
        };
        let data = bytes.get(..size).ok_or(DecodeError::Truncated {
            address,
            needed: size,
            available: bytes.len(),
        })?;
        let mut aligned = [0; 4];
        aligned[..size].copy_from_slice(data);
        let word = u32::from_le_bytes(aligned);
        let private: Option<&[u8]> = match (self.0, size) {
            (Profile::Tc110, 2) => Some(include_bytes!("data/v11016.bin")),
            (Profile::Tc110, 4) => Some(include_bytes!("data/v11032.bin")),
            (Profile::Tc161, 4) => Some(include_bytes!("data/v16132.bin")),
            (Profile::Tc162, 2) => Some(include_bytes!("data/v16216.bin")),
            (Profile::Tc162, 4) => Some(include_bytes!("data/v16232.bin")),
            _ => None,
        };
        let common: &[u8] = if size == 2 {
            include_bytes!("data/16.bin")
        } else {
            include_bytes!("data/32.bin")
        };
        let lookup = |table: &[u8]| {
            tablegen::traverse(
                table,
                word,
                |p| data::FEATURES[p as usize] & (self.0 as u8) != 0,
                |uid, _, _| data::DESCRIPTORS[usize::from(uid)].as_ref(),
            )
        };
        private
            .and_then(lookup)
            .or_else(|| lookup(common))
            .map(|d| d.lower(word, address, size as u8))
            .ok_or(DecodeError::Invalid { address })
    }
}
