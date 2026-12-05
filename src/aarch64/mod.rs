//! AArch64 little- and big-endian instruction decoding.
mod aliases;
#[cfg(feature = "capstone5")]
mod capstone5;
mod decode;
mod detail;
mod metadata;
mod writer;
pub use crate::{Access, Endian};
use crate::{Backend, DecodeError, InstructionSize};
use std::fmt;
use writer::Layout;

/// Default syntax and alias operands match a detail-enabled Capstone handle.
#[derive(Clone, Copy, Debug, Default)]
pub struct AArch64 {
    pub endian: Endian,
    pub apple_proprietary: bool,
    pub relative_offsets: bool,
    pub real_operands: bool,
    pub register_aliases: bool,
    pub explicit_wide_immediates: bool,
    pub unsigned_immediates: bool,
}
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct InstructionId(pub u16);
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Register(pub u16);
include!("data/ids.inc.rs");

impl Register {
    pub fn name(self) -> Option<&'static str> {
        writer::register_name(self.0).filter(|name| !name.is_empty())
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Memory {
    pub base: Option<Register>,
    pub index: Option<Register>,
    pub displacement: i64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OperandValue {
    Invalid,
    Register(Register),
    Immediate(i64),
    CImmediate(i64),
    FloatingPoint(f64),
    Memory(Memory),
    System {
        kind: u8,
        subtype: u8,
        value: i64,
    },
    Predicate {
        reg: Register,
        vector_select: Option<Register>,
        index: i32,
    },
    Matrix {
        kind: u8,
        tile: Register,
        slice: Option<Register>,
        offset: u16,
        end: Option<u16>,
        vertical: bool,
    },
    ImmediateRange {
        first: u16,
        offset: u16,
    },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Operand {
    pub value: OperandValue,
    pub access: Access,
    /// Capstone AArch64 shifter and extender IDs. Register shifts carry the register ID.
    pub shift: Option<(u8, u32)>,
    pub extender: Option<u8>,
    /// Element count in the upper byte, element size in bits in the lower byte.
    pub arrangement: u16,
    pub lane: Option<i32>,
    pub vector_register: bool,
    pub list_member: bool,
}
impl Operand {
    fn new(value: OperandValue, access: Access) -> Self {
        Self {
            value,
            access,
            shift: None,
            extender: None,
            arrangement: 0,
            lane: None,
            vector_register: false,
            list_member: false,
        }
    }
}
#[derive(Debug)]
pub struct Instruction {
    pub address: u64,
    pub word: u32,
    pub id: InstructionId,
    pub alias_id: Option<InstructionId>,
    pub operands: Vec<Operand>,
    pub registers_read: Vec<Register>,
    pub registers_written: Vec<Register>,
    pub writeback: bool,
    pub post_index: bool,
    pub condition: Option<u8>,
    pub updates_flags: bool,
    pub soft_fail: bool,
    opcode: u16,
    layout: Layout,
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        4
    }
}
/// Return the encoding selected by the ARM64 decision tables in Capstone 5.0.9.
/// Additional dynamic operand constraints are checked when constructing an instruction.
#[cfg(feature = "capstone5")]
pub fn capstone5_encoding(word: u32) -> Option<(u16, &'static str)> {
    capstone5::opcode(word)
}

impl Instruction {
    pub fn size(&self) -> usize {
        4
    }
    /// Index in the pinned development revision's instruction table.
    pub fn raw_opcode(&self) -> u16 {
        self.opcode
    }
    /// LLVM instruction-table identifier for the selected encoding.
    pub fn encoding_name(&self) -> &'static str {
        metadata::opcode(self.opcode).0
    }
    pub fn mnemonic(&self) -> &str {
        self.layout.mnemonic
    }
    pub fn write_operands(&self, out: &mut impl fmt::Write) -> fmt::Result {
        self.layout.fmt_operands(out)
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.layout, f)
    }
}
impl Backend for AArch64 {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let first = bytes.first_chunk::<4>().ok_or(DecodeError::Truncated {
            address,
            needed: 4,
            available: bytes.len(),
        })?;
        let word = match self.endian {
            Endian::Little => u32::from_le_bytes(*first),
            Endian::Big => u32::from_be_bytes(*first),
        };
        let raw = decode::decode(word, address, self.apple_proprietary)
            .ok_or(DecodeError::Invalid { address })?;
        let (name, meta) = metadata::opcode(raw.opcode);
        let unsupported = || DecodeError::Unsupported {
            address,
            opcode: name,
        };
        let manual = aliases::special(&raw, name, self.explicit_wide_immediates);
        let generated = manual.is_none();
        let mut layout = manual
            .or_else(|| writer::lower(&raw, address, true, self.relative_offsets))
            .ok_or_else(unsupported)?;
        let real = if self.real_operands && layout.alias {
            Some(
                writer::lower(&raw, address, false, self.relative_offsets)
                    .ok_or_else(unsupported)?,
            )
        } else {
            None
        };
        let info = detail::collect(
            &raw,
            &layout,
            real.as_ref(),
            generated,
            address,
            self.unsigned_immediates,
        );
        let alias_id = layout
            .alias
            .then(|| InstructionId(metadata::alias_id(layout.mnemonic)));
        if self.register_aliases {
            aliases::register_names(&mut layout);
        }
        if self.unsigned_immediates {
            layout.unsigned_immediates();
        }
        Ok(Instruction {
            address,
            word,
            id: InstructionId(meta.id),
            alias_id,
            operands: info.operands,
            registers_read: info.read,
            registers_written: info.written,
            writeback: info.writeback,
            post_index: info.post_index,
            condition: info.condition,
            updates_flags: info.updates_flags,
            soft_fail: raw.soft_fail,
            opcode: raw.opcode,
            layout,
        })
    }
}
