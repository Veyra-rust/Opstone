//! XCore decoding and public detail conventions from Capstone 5.0.9.
use crate::{tablegen, Backend, DecodeError, InstructionSize};
use std::fmt;
mod tables;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct XCore;
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Register(pub u8);
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct InstructionId(pub u8);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Memory {
    pub base: Register,
    pub index: Register,
    pub displacement: i32,
    pub direction: i8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(i32),
    Memory(Memory),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EncodedOperand {
    Register(Register),
    Immediate(i32),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Part {
    Text(&'static str),
    Arg(u8),
    Open(i32),
    Close(u8),
    FixedReg(Register),
    FixedMem(Register, Register, i32),
}
#[derive(Clone, Copy)]
enum Atom {
    Reg(usize),
    Imm(usize),
    Bit(usize),
}
#[derive(Debug, Eq, PartialEq)]
struct Descriptor {
    name: &'static str,
    id: InstructionId,
    reads: &'static [Register],
    writes: &'static [Register],
    jump: bool,
    parts: &'static [Part],
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    pub operands: Vec<Operand>,
    pub encoded_operands: Vec<EncodedOperand>,
    pub registers_read: &'static [Register],
    pub registers_written: &'static [Register],
    pub is_jump: bool,
    descriptor: &'static Descriptor,
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        usize::from(self.size)
    }
}
impl Instruction {
    pub fn mnemonic(&self) -> &'static str {
        self.descriptor.name
    }
    pub fn write_operands(&self, out: &mut impl fmt::Write) -> fmt::Result {
        self.write_operands_with(out, |w, n| match n {
            ..=-10 => write!(w, "-0x{:x}", n.unsigned_abs()),
            10.. => write!(w, "0x{n:x}"),
            _ => write!(w, "{n}"),
        })
    }
    /// Render the normal operand layout with caller-supplied immediate formatting.
    pub fn write_operands_with<W: fmt::Write>(
        &self,
        out: &mut W,
        mut number: impl FnMut(&mut W, i32) -> fmt::Result,
    ) -> fmt::Result {
        for p in self.descriptor.parts {
            match p {
                Part::Text(s) => out.write_str(s)?,
                Part::Arg(n) => match self.encoded_operands.get(usize::from(*n)) {
                    Some(EncodedOperand::Register(r)) => {
                        out.write_str(r.name().ok_or(fmt::Error)?)?
                    }
                    Some(EncodedOperand::Immediate(i)) => number(out, *i)?,
                    None => (),
                },
                _ => (),
            }
        }
        Ok(())
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic())?;
        if self
            .descriptor
            .parts
            .iter()
            .any(|p| matches!(p, Part::Text(_) | Part::Arg(_)))
        {
            f.write_str(" ")?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
fn public_operands(parts: &[Part], raw: &[EncodedOperand]) -> Vec<Operand> {
    let mut result = Vec::new();
    let mut pending = None;
    for part in parts {
        match *part {
            Part::Open(base) => {
                let direction = if base == -0xffff { -1 } else { 1 };
                let reused = base.unsigned_abs() == 0xffff;
                let base = if reused {
                    match result.pop() {
                        Some(Operand::Register(r)) => r,
                        _ => Register::INVALID,
                    }
                } else {
                    Register(base as u8)
                };
                pending = Some(Memory {
                    base,
                    index: Register::INVALID,
                    displacement: 0,
                    direction,
                });
            }
            Part::Close(index) => {
                if let Some(mut mem) = pending.take() {
                    if index != 0 {
                        mem.index = Register(index);
                        result.push(Operand::Memory(mem));
                    }
                }
            }
            Part::Arg(n) => {
                if let Some(op) = raw.get(usize::from(n)) {
                    match (pending.as_mut(), op) {
                        (Some(mem), EncodedOperand::Register(r))
                            if mem.base == Register::INVALID =>
                        {
                            mem.base = *r
                        }
                        (Some(mem), EncodedOperand::Register(r)) => mem.index = *r,
                        (Some(mem), EncodedOperand::Immediate(i)) => mem.displacement = *i,
                        (None, EncodedOperand::Register(r)) => result.push(Operand::Register(*r)),
                        (None, EncodedOperand::Immediate(i)) => result.push(Operand::Immediate(*i)),
                    }
                }
            }
            Part::FixedReg(r) => result.push(Operand::Register(r)),
            Part::FixedMem(base, index, displacement) => result.push(Operand::Memory(Memory {
                base,
                index,
                displacement,
                direction: 1,
            })),
            Part::Text(_) => (),
        }
    }
    result
}
fn register(value: u32, allow_special: bool) -> Option<Register> {
    if value < 12 {
        Some(Register(Register::R0.0 + value as u8))
    } else if allow_special {
        [Register::CP, Register::DP, Register::SP, Register::LR]
            .get((value - 12) as usize)
            .copied()
    } else {
        None
    }
}
fn unpack_two(word: u32) -> Option<[u32; 2]> {
    let high = (word >> 6) & 31;
    if high < 27 || (high == 31 && word & 32 != 0) {
        return None;
    }
    let code = high - 27 + if word & 32 != 0 { 5 } else { 0 };
    Some([
        ((code % 3) << 2) | ((word >> 2) & 3),
        ((code / 3) << 2) | (word & 3),
    ])
}
fn unpack_three(word: u32) -> Option<[u32; 3]> {
    let code = (word >> 6) & 31;
    (code < 27).then_some([
        ((code % 3) << 2) | ((word >> 4) & 3),
        (((code / 3) % 3) << 2) | ((word >> 2) & 3),
        ((code / 9) << 2) | (word & 3),
    ])
}

fn decode_fields(mut uid: u16, mut recipe: usize, word: u32) -> Option<(u16, Vec<EncodedOperand>)> {
    use EncodedOperand::{Immediate as Imm, Register as Reg};
    let mut fields = [0u32; 6];
    let mut ops = Vec::new();
    match recipe {
        0 => return Some((uid, ops)),
        1 => {
            ops.push(Reg(register(word & 15, false)?));
            return Some((uid, ops));
        }
        10..=14 | 18 | 19 | 27..=31 | 35 | 36 => {
            let long = recipe >= 27;
            let regword = if long { word >> 16 } else { word };
            if matches!(recipe, 10 | 12 | 14 | 27 | 29 | 31) {
                ops.push(Reg(register(
                    (regword >> 6) & 15,
                    matches!(recipe, 10 | 27),
                )?));
            }
            let width = if matches!(recipe, 18 | 19 | 35 | 36) {
                10
            } else {
                6
            };
            let low = regword & ((1 << width) - 1);
            let imm = if long {
                ((word & 1023) << width) | low
            } else {
                low
            };
            let imm = imm as i32;
            ops.push(Imm(if matches!(recipe, 13 | 14 | 19 | 30 | 31 | 36) {
                -imm
            } else {
                imm
            }));
            return Some((uid, ops));
        }
        2 | 4 | 6..=9 | 15 | 20 | 26 => {
            if let Some(mut pair) = unpack_two(word) {
                if recipe == 4 {
                    pair.swap(0, 1);
                }
                fields[..2].copy_from_slice(&pair);
            } else {
                (uid, recipe) = if recipe == 20 || recipe == 26 {
                    tables::long_fallback(((word >> 27) << 4) | ((word >> 16) & 15))?
                } else {
                    tables::short_fallback((word >> 11) & 31)?
                };
                fields[..3].copy_from_slice(&unpack_three(word)?);
            }
        }
        _ => {
            fields[..3].copy_from_slice(&unpack_three(word)?);
            match recipe {
                22 | 23 => fields[3] = (word >> 16) & 15,
                24 => {
                    if let Some(pair) = unpack_two(word >> 16) {
                        fields[3..5].copy_from_slice(&pair)
                    } else {
                        (uid, recipe) = tables::five_fallback(word >> 27)?;
                        fields[3..].copy_from_slice(&unpack_three(word >> 16)?);
                    }
                }
                25 => fields[3..].copy_from_slice(&unpack_three(word >> 16)?),
                _ => (),
            }
        }
    }
    for &a in tables::atoms(recipe) {
        ops.push(match a {
            Atom::Reg(i) => Reg(register(fields[i], false)?),
            Atom::Imm(i) => Imm(fields[i] as i32),
            Atom::Bit(i) => Imm(*[32, 1, 2, 3, 4, 5, 6, 7, 8, 16, 24, 32].get(fields[i] as usize)?),
        });
    }
    Some((uid, ops))
}

impl Backend for XCore {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let truncated = |needed| DecodeError::Truncated {
            address,
            needed,
            available: bytes.len(),
        };
        let first = bytes.get(..2).ok_or_else(|| truncated(2))?;
        let half = u32::from(u16::from_le_bytes([first[0], first[1]]));
        let run = |table: &[u8], word| {
            tablegen::traverse(
                table,
                word,
                |_| true,
                |uid, recipe, _| decode_fields(uid, recipe, word),
            )
        };
        let (size, (uid, encoded_operands)) =
            if let Some(record) = run(include_bytes!("decoder16.bin"), half) {
                (2, record)
            } else {
                let next = bytes.get(2..4).ok_or_else(|| truncated(4))?;
                let word = half | (u32::from(u16::from_le_bytes([next[0], next[1]])) << 16);
                (
                    4,
                    run(include_bytes!("decoder32.bin"), word)
                        .ok_or(DecodeError::Invalid { address })?,
                )
            };
        let desc = tables::DESCRIPTORS
            .get(usize::from(uid))
            .and_then(Option::as_ref)
            .ok_or(DecodeError::Invalid { address })?;
        let operands = public_operands(desc.parts, &encoded_operands);
        Ok(Instruction {
            address,
            size,
            id: desc.id,
            operands,
            encoded_operands,
            registers_read: desc.reads,
            registers_written: desc.writes,
            is_jump: desc.jump,
            descriptor: desc,
        })
    }
}
