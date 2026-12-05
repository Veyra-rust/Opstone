//! Texas Instruments TMS320C64x instructions, predicates and functional-unit detail.
use crate::{tablegen, Backend, DecodeError, Endian, InstructionSize};
use std::fmt::{self, Write};
mod tables;
use tables::Action;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tms320C64x {
    pub endian: Endian,
    /// The stable printer gates cross-path operands, predicates and unit suffixes on detail.
    pub detail: bool,
}
impl Default for Tms320C64x {
    fn default() -> Self {
        Self {
            endian: Endian::Little,
            detail: true,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Register(pub u8);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct InstructionId(pub u8);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Displacement {
    Constant(u16),
    Register(Register),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Modification {
    None,
    Pre,
    Post,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Memory {
    pub base: Register,
    pub displacement: Displacement,
    pub unit: u8,
    pub scaled: bool,
    pub forward: bool,
    pub modification: Modification,
    pub long_offset: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(i64),
    Memory(Memory),
    RegisterPair(Register),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct FunctionalUnit {
    pub unit: u8,
    pub side: u8,
    pub crosspath: u8,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub id: InstructionId,
    pub canonical_id: InstructionId,
    pub operands: Vec<Operand>,
    pub condition: Option<Register>,
    pub condition_zero: bool,
    pub unit: FunctionalUnit,
    pub parallel: bool,
    pub registers_read: &'static [Register],
    pub registers_written: &'static [Register],
    pub groups: &'static [u8],
    base_mnemonic: &'static str,
    fixed_operand: &'static str,
    mvc_source: bool,
    detail: bool,
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        4
    }
}
impl Register {
    fn other_bank(self) -> Self {
        if (Self::A0.0..=Self::A31.0).contains(&self.0) {
            Self(self.0 + 32)
        } else if (Self::B0.0..=Self::B31.0).contains(&self.0) {
            Self(self.0 - 32)
        } else {
            self
        }
    }
    fn text(self) -> &'static str {
        self.name().unwrap_or("")
    }
}
impl Instruction {
    /// The base mnemonic, fixed operand text and control-register source spelling
    /// used before the stable predicate/issue-unit post-printer.
    #[doc(hidden)]
    pub fn writer_layout(&self) -> (&'static str, &'static str, bool) {
        (self.base_mnemonic, self.fixed_operand, self.mvc_source)
    }
    pub fn write_mnemonic(&self, out: &mut impl Write) -> fmt::Result {
        if let Some(reg) = self.condition {
            write!(
                out,
                "[{}{}] ",
                if self.condition_zero { '!' } else { ' ' },
                reg.text()
            )?;
        }
        out.write_str(self.base_mnemonic)?;
        if self.detail {
            if let Some(unit) = self
                .unit
                .unit
                .checked_sub(1)
                .and_then(|n| ["D", "L", "M", "S"].get(usize::from(n)))
            {
                write!(out, ".{unit}")?;
                if let Some(base) = self.operands.iter().find_map(|op| {
                    if let Operand::Memory(m) = op {
                        Some(m.base)
                    } else {
                        None
                    }
                }) {
                    write!(out, "{}T", if base.0 >= Register::B0.0 { 2 } else { 1 })?;
                }
                write!(out, "{}", self.unit.side)?;
            }
            if self.unit.crosspath > 0 {
                out.write_char('X')?;
            }
        }
        Ok(())
    }
    pub fn write_operands(&self, out: &mut impl Write) -> fmt::Result {
        out.write_str(self.fixed_operand)?;
        for (idx, op) in self.operands.iter().enumerate() {
            if idx != 0 {
                out.write_str(", ")?;
            }
            match *op {
                Operand::Register(r) if self.mvc_source && idx == 0 && r == Register::EFR => {
                    out.write_str("EFR")?
                }
                Operand::Register(r) if self.mvc_source && idx == 0 && r == Register::IFR => {
                    out.write_str("IFR")?
                }
                Operand::Register(r) => out.write_str(r.text())?,
                Operand::RegisterPair(r) => {
                    write!(out, "{}:{}", Register(r.0 + 1).text(), r.text())?
                }
                Operand::Immediate(i) => tablegen::legacy::number(i, out)?,
                Operand::Memory(m) => m.write(out)?,
            }
        }
        if self.parallel {
            if !self.operands.is_empty() || !self.fixed_operand.is_empty() {
                out.write_char('\t')?;
            }
            out.write_str("||")?;
        }
        Ok(())
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_mnemonic(f)?;
        if !self.operands.is_empty() || !self.fixed_operand.is_empty() || self.parallel {
            f.write_char(' ')?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
impl Memory {
    fn write(self, out: &mut impl Write) -> fmt::Result {
        let sign = if self.forward { '+' } else { '-' };
        out.write_char('*')?;
        if self.modification != Modification::Post {
            out.write_char(sign)?;
        }
        if self.modification == Modification::Pre {
            out.write_char(sign)?;
        }
        out.write_str(self.base.text())?;
        if self.modification == Modification::Post {
            write!(out, "{sign}{sign}")?;
        }
        let bracket = self.scaled || self.long_offset;
        out.write_char(if bracket { '[' } else { '(' })?;
        match self.displacement {
            Displacement::Constant(d) if self.long_offset => write!(out, "0x{d:x}")?,
            Displacement::Constant(d) => write!(out, "{d}")?,
            Displacement::Register(r) => out.write_str(r.text())?,
        }
        out.write_char(if bracket { ']' } else { ')' })
    }
}
type Op = (Action, &'static [(u8, u8, u8)]);
#[derive(Clone, Copy)]
enum Print {
    Operand(usize),
    RegPair(usize),
    MemOperand(usize),
    MemOperand2(usize),
}
struct Descriptor {
    id: InstructionId,
    name: &'static str,
    fixed: &'static str,
    mvc_source: bool,
    prints: &'static [Print],
    reads: &'static [Register],
    writes: &'static [Register],
    groups: &'static [u8],
    aliases: &'static [InstructionId],
}
fn signed(value: u32, width: u32) -> i32 {
    ((value << (32 - width)) as i32) >> (32 - width)
}
fn memory(value: u32, scaled: bool) -> Option<Memory> {
    let index = (value >> 10) & 31;
    let offset = (value >> 5) & 31;
    let mode = (value >> 1) & 15;
    // The public stable decoder rejects indices that its register-bank conversion
    // would place beyond the bounds of its 32-entry GP lookup.
    if index >= u32::from(Register::A0.0) || matches!(mode, 2 | 3 | 6 | 7) {
        return None;
    }
    let displacement = if mode & 4 == 0 {
        Displacement::Constant(offset as u16)
    } else {
        if offset >= u32::from(Register::A0.0) {
            return None;
        }
        Displacement::Register(Register(Register::A0.0 + offset as u8))
    };
    Some(Memory {
        base: Register(Register::A0.0 + index as u8),
        displacement,
        unit: 1 + (value & 1) as u8,
        scaled,
        forward: mode & 1 != 0,
        modification: if mode & 8 == 0 {
            Modification::None
        } else if mode & 2 == 0 {
            Modification::Pre
        } else {
            Modification::Post
        },
        long_offset: false,
    })
}
fn swap_bank(op: &mut Operand) {
    if let Operand::Register(reg) = op {
        *reg = reg.other_bank();
    }
}
#[derive(Default)]
struct Fields {
    operands: Vec<Operand>,
    condition: Option<Register>,
    zero: bool,
    unit: FunctionalUnit,
    parallel: bool,
}
impl Fields {
    fn decode(recipe: usize, word: u32, address: u64, detail: bool) -> Option<Self> {
        use Action::*;
        let mut fields = Fields::default();
        for &(kind, bits) in *tables::RECIPES.get(recipe)? {
            let v = bits.iter().fold(0, |value, &(start, width, dst)| {
                value | ((word >> start) & ((1 << width) - 1)) << dst
            });
            let op = match kind {
                Imm => Operand::Immediate(i64::from(v)),
                Nop => Operand::Immediate(i64::from(v) + 1),
                GPRegsRegisterClass | RegPair5 | RegPair4 => {
                    let index = if matches!(kind, RegPair4) { v * 2 } else { v };
                    Operand::Register(Register(Register::A0.0 + index as u8))
                }
                ControlRegsRegisterClass => {
                    let reg = *tables::CONTROL.get(v as usize)?;
                    if reg == Register::INVALID {
                        return None;
                    }
                    Operand::Register(reg)
                }
                Scst5 | Scst16 => Operand::Immediate(i64::from(signed(
                    v,
                    if matches!(kind, Scst5) { 5 } else { 16 },
                ))),
                PCRelScst7 | PCRelScst10 | PCRelScst12 | PCRelScst21 => {
                    let width = match kind {
                        PCRelScst7 => 7,
                        PCRelScst10 => 10,
                        PCRelScst12 => 12,
                        _ => 21,
                    };
                    Operand::Immediate(
                        (address & !31).wrapping_add_signed(i64::from(signed(v, width)) * 4) as i64,
                    )
                }
                MemOperand | MemOperandSc => {
                    Operand::Memory(memory(v, matches!(kind, MemOperand) || v & (1 << 15) != 0)?)
                }
                MemOperand2 => Operand::Memory(Memory {
                    base: if v & 1 == 0 {
                        Register::B14
                    } else {
                        Register::B15
                    },
                    displacement: Displacement::Constant((v >> 1) as u16),
                    unit: 2,
                    scaled: false,
                    forward: true,
                    modification: Modification::None,
                    long_offset: true,
                }),
                Side => {
                    if v != 0 {
                        fields.operands.iter_mut().for_each(swap_bank);
                    }
                    fields.unit.side = v as u8 + 1;
                    continue;
                }
                _ if !detail => continue,
                CrosspathX1 | CrosspathX2 | CrosspathX3 => {
                    if v != 0 {
                        let idx = match kind {
                            CrosspathX1 => 0,
                            CrosspathX2 => 1,
                            _ => 2,
                        };
                        fields.unit.crosspath = if idx == 2 { 2 } else { 1 };
                        if let Some(op) = fields.operands.get_mut(idx) {
                            swap_bank(op);
                        }
                    }
                    continue;
                }
                CondRegister => {
                    fields.condition = [
                        None,
                        Some(Register::B0),
                        Some(Register::B1),
                        Some(Register::B2),
                        Some(Register::A1),
                        Some(Register::A2),
                        Some(Register::A0),
                        None,
                    ][v as usize];
                    continue;
                }
                CondRegisterZero => {
                    fields.zero = v != 0;
                    continue;
                }
                Parallel => {
                    fields.parallel = v != 0;
                    continue;
                }
            };
            fields.operands.push(op);
        }
        Some(fields)
    }
}
fn alias(id: InstructionId, raw: &[Operand]) -> Option<(&'static str, Vec<Operand>)> {
    use InstructionId as I;
    use Operand::{Immediate, Register};
    match (id, raw) {
        (I::SUB, [dst @ Register(_), src @ Register(_), Immediate(n)]) if *n < 0 => {
            Some(("SUB", vec![*src, Immediate(-n), *dst]))
        }
        (I::MV, [dst @ Register(_), src @ Register(_), Immediate(0)]) => {
            Some(("MV", vec![*src, *dst]))
        }
        (I::NOT, [dst @ Register(_), src @ Register(_), Immediate(-1)]) => {
            Some(("NOT", vec![*src, *dst]))
        }
        (I::NEG, [dst @ Register(_), src @ Register(_), Immediate(0)]) => {
            Some(("NEG", vec![*src, *dst]))
        }
        (I::ZERO, [dst @ Register(_), Immediate(0)]) => Some(("ZERO", vec![*dst])),
        (I::ZERO, [dst @ Register(_), Register(a), Register(b)]) if a == b => {
            Some(("ZERO", vec![*dst]))
        }
        (I::SWAP2, [dst @ Register(_), src @ Register(a), Register(b)]) if a == b => {
            Some(("SWAP2", vec![*src, *dst]))
        }
        (I::IDLE, [Immediate(16)]) => Some(("IDLE", vec![])),
        _ => None,
    }
}
impl Backend for Tms320C64x {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let raw = bytes.first_chunk::<4>().ok_or(DecodeError::Truncated {
            address,
            needed: 4,
            available: bytes.len(),
        })?;
        let word = match self.endian {
            Endian::Little => u32::from_le_bytes(*raw),
            Endian::Big => u32::from_be_bytes(*raw),
        };
        let (desc, mut fields) = tablegen::traverse(
            include_bytes!("decoder32.bin"),
            word,
            |_| true,
            |uid, recipe, _| {
                Some((
                    tables::DESCRIPTORS.get(usize::from(uid))?.as_ref()?,
                    Fields::decode(recipe, word, address, self.detail)?,
                ))
            },
        )
        .ok_or(DecodeError::Invalid { address })?;
        fields.unit.unit = desc
            .groups
            .iter()
            .find(|&&g| (128..=132).contains(&g))
            .map_or(0, |g| g - 127);
        let (id, base_mnemonic, operands) = if let Some(alias) = desc
            .aliases
            .iter()
            .find_map(|id| alias(*id, &fields.operands).map(|(name, ops)| (*id, name, ops)))
        {
            alias
        } else if desc.id == InstructionId::NOP && fields.operands == [Operand::Immediate(1)] {
            (desc.id, "NOP", vec![])
        } else {
            let mut ops = Vec::with_capacity(desc.prints.len());
            for print in desc.prints {
                let op = match *print {
                    Print::Operand(i) | Print::MemOperand(i) | Print::MemOperand2(i) => {
                        fields.operands.get(i).copied()
                    }
                    Print::RegPair(i) => match fields.operands.get(i) {
                        Some(Operand::Register(r)) => Some(Operand::RegisterPair(*r)),
                        _ => None,
                    },
                }
                .ok_or(DecodeError::Invalid { address })?;
                ops.push(op);
            }
            (desc.id, desc.name, ops)
        };
        Ok(Instruction {
            address,
            id,
            canonical_id: desc.id,
            operands,
            condition: fields.condition,
            condition_zero: fields.zero,
            unit: fields.unit,
            parallel: fields.parallel,
            registers_read: desc.reads,
            registers_written: desc.writes,
            groups: desc.groups,
            base_mnemonic,
            fixed_operand: desc.fixed,
            mvc_source: desc.mvc_source,
            detail: self.detail,
        })
    }
}
