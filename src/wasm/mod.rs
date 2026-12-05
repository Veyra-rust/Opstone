//! WebAssembly opcodes and operand conventions from Capstone 5.0.9.
use crate::{Backend, DecodeError, InstructionSize};
use std::fmt;
mod tables;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Wasm;
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct InstructionId(pub u8);

impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        Some(tables::OPCODES[usize::from(self.0)]?.name)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Group {
    Numeric = 8,
    Parametric,
    Variable,
    Memory,
    Control,
}

#[derive(Clone, Copy)]
enum Layout {
    None,
    Var32,
    Var64,
    Fixed32,
    Fixed64,
    Int7,
    Memory,
    BranchTable,
}
#[derive(Clone, Copy)]
struct Descriptor {
    name: &'static str,
    group: Group,
    layout: Layout,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperandValue {
    Int7(i8),
    VarUint32(u32),
    VarUint64(u64),
    /// Raw IEEE-754 bit pattern of a floating-point constant.
    Uint32(u32),
    Uint64(u64),
    BranchTable {
        address: u64,
        targets: Vec<u32>,
        default_target: u32,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Operand {
    pub value: OperandValue,
    pub size: u16,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u16,
    pub id: InstructionId,
    pub group: Group,
    pub operands: Vec<Operand>,
    mnemonic: &'static str,
}

impl Instruction {
    pub fn mnemonic(&self) -> &'static str {
        self.mnemonic
    }
    pub fn write_operands(&self, out: &mut impl fmt::Write) -> fmt::Result {
        for (index, op) in self.operands.iter().enumerate() {
            if index != 0 {
                out.write_str(", ")?;
            }
            match &op.value {
                OperandValue::Int7(n) => write!(out, "{n}")?,
                OperandValue::VarUint32(n) => write!(out, "0x{n:x}")?,
                OperandValue::VarUint64(n) => write!(out, "0x{n:x}")?,
                OperandValue::Uint32(n) => write!(out, "0x{n:2x}")?,
                OperandValue::Uint64(n) => write!(out, "0x{n:2x}")?,
                OperandValue::BranchTable {
                    address,
                    targets,
                    default_target,
                } => write!(
                    out,
                    "0x{:x}, [0x{:x}], 0x{default_target:x}",
                    targets.len(),
                    *address as u32
                )?,
            }
        }
        Ok(())
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic)?;
        if !self.operands.is_empty() {
            f.write_str(" ")?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        usize::from(self.size)
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
    address: u64,
}
impl Reader<'_> {
    fn invalid(&self) -> DecodeError {
        DecodeError::Invalid {
            address: self.address,
        }
    }
    fn truncated(&self, needed: usize) -> DecodeError {
        DecodeError::Truncated {
            address: self.address,
            needed,
            available: self.bytes.len(),
        }
    }
    fn take<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let end = self.pos + N;
        let data = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| self.truncated(end))?;
        self.pos = end;
        Ok(data.try_into().expect("fixed-length slice"))
    }
    fn varuint(&mut self, bits: u32) -> Result<u64, DecodeError> {
        let mut value = 0;
        for shift in (0..bits).step_by(7) {
            let [b] = self.take()?;
            let payload = u64::from(b & 0x7f);
            if payload >= 1 << (bits - shift).min(7) {
                return Err(self.invalid());
            }
            value |= payload << shift;
            if b & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(self.invalid())
    }
    fn branch_table(&mut self) -> Result<OperandValue, DecodeError> {
        let count = self.varuint(32)? as usize;
        // Each target and the default use at least one byte. The stable instruction
        // length is a u16. Bound the allocation before interpreting individual labels.
        if count >= usize::from(u16::MAX) - self.pos {
            return Err(self.invalid());
        }
        let minimum = self.pos + count + 1;
        if minimum > self.bytes.len() {
            return Err(self.truncated(minimum));
        }
        let address = self.address.wrapping_add(self.pos as u64);
        let mut targets = Vec::with_capacity(count);
        for _ in 0..count {
            targets.push(self.varuint(32)? as u32);
        }
        let default_target = self.varuint(32)? as u32;
        Ok(OperandValue::BranchTable {
            address,
            targets,
            default_target,
        })
    }
    fn operand(&mut self, layout: Layout) -> Result<Operand, DecodeError> {
        let start = self.pos;
        let value = match layout {
            Layout::Var32 | Layout::Memory => OperandValue::VarUint32(self.varuint(32)? as u32),
            Layout::Var64 => OperandValue::VarUint64(self.varuint(64)?),
            Layout::Fixed32 => OperandValue::Uint32(u32::from_le_bytes(self.take()?)),
            Layout::Fixed64 => OperandValue::Uint64(u64::from_le_bytes(self.take()?)),
            Layout::Int7 => {
                let [b] = self.take()?;
                OperandValue::Int7(if b == 0x40 { -1 } else { (b & 0x7f) as i8 })
            }
            Layout::BranchTable => self.branch_table()?,
            Layout::None => unreachable!("operand-free layout"),
        };
        let size = u16::try_from(self.pos - start).map_err(|_| self.invalid())?;
        Ok(Operand { value, size })
    }
}
impl Backend for Wasm {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let mut reader = Reader {
            bytes,
            pos: 0,
            address,
        };
        let [byte] = reader.take()?;
        let opcode = tables::OPCODES[usize::from(byte)].ok_or_else(|| reader.invalid())?;
        let operands = match opcode.layout {
            Layout::None => Vec::new(),
            Layout::Memory => vec![
                reader.operand(Layout::Var32)?,
                reader.operand(Layout::Var32)?,
            ],
            layout => vec![reader.operand(layout)?],
        };
        Ok(Instruction {
            address,
            size: u16::try_from(reader.pos).map_err(|_| reader.invalid())?,
            id: InstructionId(byte),
            group: opcode.group,
            operands,
            mnemonic: opcode.name,
        })
    }
}
