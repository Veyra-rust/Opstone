//! Classic and extended BPF, following Capstone 5.0.9's encoding and public ID space.
mod decode;
mod ids;
use crate::{Access, Backend, DecodeError, Endian, Flow, InstructionSize};
use std::fmt;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Mode {
    #[default]
    Classic,
    Extended,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Bpf {
    pub mode: Mode,
    pub endian: Endian,
}
impl Bpf {
    pub const fn new(mode: Mode, endian: Endian) -> Self {
        Self { mode, endian }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct InstructionId(pub u8);
impl InstructionId {
    pub fn name(self, mode: Mode) -> Option<&'static str> {
        match (mode, self) {
            (Mode::Classic, Self::LD) => Some("ld"),
            (Mode::Classic, Self::LDX) => Some("ldx"),
            (Mode::Classic, Self::ST) => Some("st"),
            (Mode::Classic, Self::STX) => Some("stx"),
            _ => ids::NAMES
                .get(usize::from(self.0))
                .copied()
                .filter(|s| !s.is_empty()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct Register(pub u8);
impl Register {
    pub fn name(self) -> Option<&'static str> {
        const NAMES: [&str; 13] = [
            "a", "x", "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10",
        ];
        NAMES.get(usize::from(self.0.checked_sub(1)?)).copied()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperandValue {
    Register(Register),
    Immediate(u64),
    /// Encoded unsigned count of eight-byte slots as exposed by Capstone.
    Offset(u32),
    Memory {
        base: Option<Register>,
        displacement: u32,
    },
    ScratchMemory(u32),
    HeaderLength(u32),
    PacketLength,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Operand {
    pub value: OperandValue,
    pub access: Access,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Group {
    Load = 1,
    Store,
    Alu,
    Jump,
    Call,
    Return,
    Misc,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    pub operands: Vec<Operand>,
    pub group: Group,
    mode: Mode,
    implicit_read: Option<Register>,
    implicit_write: Option<Register>,
}
impl Instruction {
    pub fn mnemonic(&self) -> &'static str {
        self.id.name(self.mode).unwrap_or("invalid")
    }
    pub fn implicit_read(&self) -> Option<Register> {
        self.implicit_read
    }
    pub fn implicit_write(&self) -> Option<Register> {
        self.implicit_write
    }
    /// Sorted and deduplicated explicit and implicit accesses, including address bases.
    pub fn registers_access(&self) -> (Vec<Register>, Vec<Register>) {
        let mut read: Vec<_> = self.implicit_read.into_iter().collect();
        let mut write: Vec<_> = self.implicit_write.into_iter().collect();
        for op in &self.operands {
            match op.value {
                OperandValue::Register(r) => {
                    if op.access.reads() {
                        read.push(r)
                    }
                    if op.access.writes() {
                        write.push(r)
                    }
                }
                OperandValue::Memory { base: Some(r), .. } => read.push(r),
                _ => (),
            }
        }
        read.sort_unstable();
        read.dedup();
        write.sort_unstable();
        write.dedup();
        (read, write)
    }
    pub fn flow(&self) -> Flow {
        match self.group {
            Group::Call => Flow::Call,
            Group::Return => Flow::Return,
            Group::Jump if self.id == InstructionId::JMP => Flow::Jump,
            Group::Jump => Flow::Conditional,
            _ => Flow::Next,
        }
    }
    /// Taken and false destinations in byte addresses. The second destination is
    /// present for classic conditionals, which encode independent true/false offsets.
    pub fn branch_targets(&self) -> (Option<u64>, Option<u64>) {
        let next = self.address.wrapping_add(u64::from(self.size));
        let mut targets = self.operands.iter().filter_map(|op| {
            let OperandValue::Offset(off) = op.value else {
                return None;
            };
            let slots = match self.mode {
                Mode::Classic => i64::from(off),
                Mode::Extended => i64::from(off as i16),
            };
            Some(next.wrapping_add_signed(slots * 8))
        });
        (targets.next(), targets.next())
    }
    pub fn write_operands(&self, out: &mut impl fmt::Write) -> fmt::Result {
        for (i, op) in self.operands.iter().enumerate() {
            if i > 0 {
                out.write_str(", ")?;
            }
            match op.value {
                OperandValue::Register(r) => out.write_str(r.name().ok_or(fmt::Error)?)?,
                OperandValue::Immediate(v) => write!(out, "{v:#x}")?,
                OperandValue::Offset(v) => write!(out, "+{v:#x}")?,
                OperandValue::ScratchMemory(v) => write!(out, "m[{v:#x}]")?,
                OperandValue::HeaderLength(v) => write!(out, "4*([{v:#x}]&0xf)")?,
                OperandValue::PacketLength => out.write_str("#len")?,
                OperandValue::Memory { base, displacement } => {
                    out.write_char('[')?;
                    if let Some(r) = base {
                        out.write_str(r.name().ok_or(fmt::Error)?)?;
                    }
                    if base.is_none() || displacement != 0 {
                        if base.is_some() {
                            out.write_char('+')?;
                        }
                        write!(out, "{displacement:#x}")?;
                    }
                    out.write_char(']')?;
                }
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
        if !self.operands.is_empty() {
            f.write_str(" ")?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
impl Backend for Bpf {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        decode::instruction(*self, bytes, address)
    }
}
