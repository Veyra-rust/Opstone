//! EVM bytecode as implemented by Capstone 5.0.9.
use crate::{Backend, DecodeError, InstructionSize};
use std::fmt;
mod tables;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Evm;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct InstructionId(pub u8);
impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        tables::OPCODES[usize::from(self.0)].map(|opcode| opcode.name)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Group {
    Jump = 1,
    Math = 8,
    StackWrite,
    StackRead,
    MemoryWrite,
    MemoryRead,
    StorageWrite,
    StorageRead,
    Halt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Descriptor {
    name: &'static str,
    pop: u8,
    push: u8,
    fee: u32,
    group: Option<Group>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub id: InstructionId,
    opcode: Descriptor,
    immediate_len: u8,
    immediate: [u8; 32],
}

impl Instruction {
    pub fn mnemonic(&self) -> &'static str {
        self.opcode.name
    }
    /// Big-endian immediate bytes with the encoded width, including leading zeros.
    pub fn push_immediate(&self) -> Option<&[u8]> {
        (self.immediate_len != 0).then(|| &self.immediate[..usize::from(self.immediate_len)])
    }
    pub fn stack_pop(&self) -> u8 {
        self.opcode.pop
    }
    pub fn stack_push(&self) -> u8 {
        self.opcode.push
    }
    /// Static fee in the pinned Capstone table.
    pub fn fee(&self) -> u32 {
        self.opcode.fee
    }
    pub fn groups(&self) -> impl Iterator<Item = Group> {
        [
            (self.stack_pop() != 0).then_some(Group::StackRead),
            (self.stack_push() != 0).then_some(Group::StackWrite),
            self.opcode.group,
        ]
        .into_iter()
        .flatten()
    }
    pub fn write_operands(&self, out: &mut impl fmt::Write) -> fmt::Result {
        if let Some(bytes) = self.push_immediate() {
            for b in bytes {
                write!(out, "{b:02x}")?;
            }
        }
        Ok(())
    }
}

impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        1 + usize::from(self.immediate_len)
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic())?;
        if self.immediate_len != 0 {
            f.write_str(" ")?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
impl Backend for Evm {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let truncated = |needed| DecodeError::Truncated {
            address,
            needed,
            available: bytes.len(),
        };
        let &byte = bytes.first().ok_or_else(|| truncated(1))?;
        let opcode = tables::OPCODES[usize::from(byte)].ok_or(DecodeError::Invalid { address })?;
        let immediate_len = match byte {
            0x60..=0x7f => byte - 0x5f,
            _ => 0,
        };
        let size = 1 + usize::from(immediate_len);
        let payload = bytes.get(1..size).ok_or_else(|| truncated(size))?;
        let mut immediate = [0; 32];
        immediate[..payload.len()].copy_from_slice(payload);
        Ok(Instruction {
            address,
            id: InstructionId(byte),
            opcode,
            immediate_len,
            immediate,
        })
    }
}
