//! MOS 6502, 65C02, W65C02 and 65816 decoding using the Capstone 5.0.9 tables.
use crate::{Backend, DecodeError, InstructionSize};
use std::fmt;
mod tables;
pub use tables::{AddressMode, Group, InstructionId, Register};
use AddressMode as Am;
use InstructionId as Id;
use Register as Reg;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Cpu {
    #[default]
    Mos6502,
    C65c02,
    W65c02,
    /// Immediate widths are supplied by the caller for the current execution state.
    W65816 {
        long_m: bool,
        long_x: bool,
    },
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Syntax {
    #[default]
    Default,
    Motorola,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Mos65xx {
    pub cpu: Cpu,
    pub syntax: Syntax,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(u16),
    Memory(u32),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub opcode: u8,
    pub id: InstructionId,
    pub address_mode: AddressMode,
    pub operands: Vec<Operand>,
    pub groups: Vec<Group>,
    pub registers_read: Vec<Register>,
    pub registers_written: Vec<Register>,
    pub modifies_flags: bool,
    syntax: Syntax,
}
#[derive(Clone, Copy)]
struct Entry(Id, Am, u8);
struct Descriptor {
    name: &'static str,
    group: Group,
    read: Reg,
    write: Reg,
    flags: bool,
}

impl Register {
    pub fn name(self) -> &'static str {
        ["invalid", "A", "X", "Y", "P", "SP", "DP", "B", "K"][self as usize]
    }
}
impl Group {
    pub fn name(self) -> Option<&'static str> {
        [
            None,
            Some("jump"),
            Some("call"),
            Some("ret"),
            Some("int"),
            Some("iret"),
            Some("branch_relative"),
        ][self as usize]
    }
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        usize::from(self.size)
    }
}
impl Instruction {
    pub fn mnemonic(&self) -> &'static str {
        let bit = usize::from((self.opcode >> 4) & 7);
        match self.id {
            Id::BBR => [
                "bbr0", "bbr1", "bbr2", "bbr3", "bbr4", "bbr5", "bbr6", "bbr7",
            ][bit],
            Id::BBS => [
                "bbs0", "bbs1", "bbs2", "bbs3", "bbs4", "bbs5", "bbs6", "bbs7",
            ][bit],
            Id::RMB => [
                "rmb0", "rmb1", "rmb2", "rmb3", "rmb4", "rmb5", "rmb6", "rmb7",
            ][bit],
            Id::SMB => [
                "smb0", "smb1", "smb2", "smb3", "smb4", "smb5", "smb6", "smb7",
            ][bit],
            _ => self.id.name().unwrap_or("invalid"),
        }
    }
    pub fn write_operands(&self, out: &mut impl fmt::Write) -> fmt::Result {
        self.write_operands_with(self.syntax, out)
    }
    /// Render the existing operands using the caller's selected hex syntax.
    pub fn write_operands_with(&self, syntax: Syntax, out: &mut impl fmt::Write) -> fmt::Result {
        let prefix = match syntax {
            Syntax::Default => "0x",
            Syntax::Motorola => "$",
        };
        match self.operands.as_slice() {
            [] => Ok(()),
            [Operand::Register(Reg::Acc)] => out.write_str("a"),
            [Operand::Immediate(n)] => {
                let digits = if self.size == 2 { 2 } else { 4 };
                write!(out, "#{prefix}{n:0digits$x}")
            }
            [Operand::Memory(a), Operand::Memory(b)] => {
                let digits = if self.address_mode == Am::ZpRel { 4 } else { 2 };
                write!(out, "{prefix}{a:02x}, {prefix}{b:0digits$x}")
            }
            [Operand::Memory(n)] => {
                let (open, digits, close) = match self.address_mode {
                    Am::Zp | Am::Int => ("", 2, ""),
                    Am::Abs | Am::Rel => ("", 4, ""),
                    Am::AbsLong => ("", 6, ""),
                    Am::ZpX => ("", 2, ", x"),
                    Am::ZpY => ("", 2, ", y"),
                    Am::AbsX => ("", 4, ", x"),
                    Am::AbsY => ("", 4, ", y"),
                    Am::AbsLongX => ("", 6, ", x"),
                    Am::AbsInd => ("(", 4, ")"),
                    Am::AbsXInd => ("(", 4, ", x)"),
                    Am::AbsIndLong => ("[", 4, "]"),
                    Am::ZpInd => ("(", 2, ")"),
                    Am::ZpXInd => ("(", 2, ", x)"),
                    Am::ZpIndY => ("(", 2, "), y"),
                    Am::ZpIndLong => ("[", 2, "]"),
                    Am::ZpIndLongY => ("[", 2, "], y"),
                    Am::Sr => ("", 2, ", s"),
                    Am::SrIndY => ("(", 2, ", s), y"),
                    _ => return Err(fmt::Error),
                };
                write!(out, "{open}{prefix}{n:0digits$x}{close}")
            }
            _ => Err(fmt::Error),
        }
    }
    fn effects(&mut self, descriptor: &Descriptor, cpu: Cpu) {
        let mode = self.address_mode;
        if descriptor.group != Group::Invalid {
            self.groups.push(descriptor.group);
        }
        if matches!(mode, Am::Rel | Am::ZpRel) {
            self.groups.push(Group::BranchRelative);
        }
        let reads = &mut self.registers_read;
        let writes = &mut self.registers_written;
        if descriptor.read != Reg::Invalid {
            reads.push(descriptor.read);
        } else {
            match mode {
                Am::Acc => reads.push(Reg::Acc),
                Am::ZpY | Am::ZpIndY | Am::AbsY | Am::ZpIndLongY => reads.push(Reg::Y),
                Am::ZpX | Am::ZpXInd | Am::AbsX | Am::AbsXInd | Am::AbsLongX => reads.push(Reg::X),
                Am::Sr => reads.push(Reg::Sp),
                Am::SrIndY => reads.extend([Reg::Sp, Reg::Y]),
                _ => (),
            }
        }
        if descriptor.write != Reg::Invalid {
            writes.push(descriptor.write);
        } else if mode == Am::Acc {
            writes.push(Reg::Acc);
        }
        match self.id {
            Id::ADC | Id::SBC | Id::ROL | Id::ROR => reads.push(Reg::P),
            Id::JSL
            | Id::JSR
            | Id::PEA
            | Id::PEI
            | Id::PER
            | Id::PHA
            | Id::PHB
            | Id::PHD
            | Id::PHK
            | Id::PHP
            | Id::PHX
            | Id::PHY
            | Id::PLA
            | Id::PLB
            | Id::PLD
            | Id::PLP
            | Id::PLX
            | Id::PLY
            | Id::RTI
            | Id::RTL
            | Id::RTS => {
                reads.push(Reg::Sp);
                writes.push(Reg::Sp);
            }
            _ => (),
        }
        if matches!(cpu, Cpu::W65816 { .. }) {
            match mode {
                Am::Zp
                | Am::ZpX
                | Am::ZpY
                | Am::ZpInd
                | Am::ZpXInd
                | Am::ZpIndY
                | Am::ZpIndLong
                | Am::ZpIndLongY => reads.push(Reg::Dp),
                Am::Block => {
                    reads.extend([Reg::Acc, Reg::X, Reg::Y]);
                    writes.extend([Reg::Acc, Reg::X, Reg::Y, Reg::B]);
                }
                _ => (),
            }
            if matches!(
                mode,
                Am::ZpInd | Am::ZpXInd | Am::ZpIndY | Am::Abs | Am::AbsX | Am::AbsY | Am::AbsXInd
            ) && !matches!(self.id, Id::PEA | Id::PEI)
            {
                reads.push(Reg::B);
            }
        }
        if descriptor.flags {
            writes.push(Reg::P);
        }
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

impl Backend for Mos65xx {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let truncated = |needed| DecodeError::Truncated {
            address,
            needed,
            available: bytes.len(),
        };
        let &opcode = bytes.first().ok_or_else(|| truncated(1))?;
        let cpu = match self.cpu {
            Cpu::Mos6502 => 0,
            Cpu::C65c02 => 1,
            Cpu::W65c02 => 2,
            Cpu::W65816 { .. } => 3,
        };
        let Entry(id, am, width) = tables::OPCODES[cpu][usize::from(opcode)];
        if id == Id::INVALID {
            return Err(DecodeError::Invalid { address });
        }
        let wide = match (self.cpu, am, id) {
            (Cpu::W65816 { long_x, .. }, Am::Imm, Id::CPX | Id::CPY | Id::LDX | Id::LDY) => long_x,
            (
                Cpu::W65816 { long_m, .. },
                Am::Imm,
                Id::ADC | Id::AND | Id::BIT | Id::CMP | Id::EOR | Id::LDA | Id::ORA | Id::SBC,
            ) => long_m,
            _ => false,
        };
        let size = 1 + width + u8::from(wide);
        let arg = bytes
            .get(1..usize::from(size))
            .ok_or_else(|| truncated(usize::from(size)))?;
        let mut buf = [0; 4];
        buf[..arg.len()].copy_from_slice(arg);
        let n = u32::from_le_bytes(buf);
        let relative = |offset: i16| {
            u32::from(
                (address as u16)
                    .wrapping_add(u16::from(size))
                    .wrapping_add_signed(offset),
            )
        };
        let operands = match am {
            Am::Imp => vec![],
            Am::Acc => vec![Operand::Register(Reg::Acc)],
            Am::Imm => vec![Operand::Immediate(n as u16)],
            Am::Rel => vec![Operand::Memory(relative(if width == 1 {
                i16::from(arg[0] as i8)
            } else {
                n as i16
            }))],
            Am::ZpRel => vec![
                Operand::Memory(u32::from(arg[0])),
                Operand::Memory(relative(i16::from(arg[1] as i8))),
            ],
            Am::Block => vec![
                Operand::Memory(u32::from(arg[1])),
                Operand::Memory(u32::from(arg[0])),
            ],
            _ => vec![Operand::Memory(n)],
        };
        let descriptor = &tables::INFO[usize::from(id.0)];
        let mut insn = Instruction {
            address,
            size,
            opcode,
            id,
            address_mode: am,
            operands,
            groups: Vec::new(),
            registers_read: Vec::new(),
            registers_written: Vec::new(),
            modifies_flags: descriptor.flags,
            syntax: self.syntax,
        };
        insn.effects(descriptor, self.cpu);
        Ok(insn)
    }
}
