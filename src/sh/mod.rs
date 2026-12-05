//! SuperH scalar, SH2A extended, FPU and DSP packet decoding.
use crate::{Backend, DecodeError, Endian, InstructionSize};
use std::fmt;

#[rustfmt::skip]
mod program;
mod format;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Register(pub u16);
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InstructionId(pub u16);
include!("ids.rs");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cpu {
    Sh1,
    Sh2,
    Sh2A,
    Sh3,
    Sh4,
    Sh4A,
}

#[derive(Clone, Copy, Debug)]
pub struct SuperH {
    bits: u32,
}
impl SuperH {
    pub fn new(cpu: Cpu, endian: Endian) -> Self {
        let cpu = match cpu {
            Cpu::Sh1 => 0,
            Cpu::Sh2 => 2,
            Cpu::Sh2A => 4,
            Cpu::Sh3 => 8,
            Cpu::Sh4 => 16,
            Cpu::Sh4A => 32,
        };
        Self {
            bits: cpu | if endian == Endian::Big { 1 << 31 } else { 0 },
        }
    }
    pub fn with_fpu(mut self, enabled: bool) -> Self {
        self.bits = (self.bits & !64) | ((enabled as u32) << 6);
        self
    }
    pub fn with_dsp(mut self, enabled: bool) -> Self {
        self.bits = (self.bits & !128) | ((enabled as u32) << 7);
        self
    }
    /// Accepts combinations allowed by the Capstone 5.0.9 SuperH mode mask.
    pub fn from_mode(bits: u32) -> Option<Self> {
        (bits & !0x8000_00fe == 0).then_some(Self { bits })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum AddressMode {
    Indirect = 1,
    PostIncrement,
    PreDecrement,
    Displacement,
    IndexedR0,
    GbrDisplacement,
    GbrIndexedR0,
    PcRelative,
    TbrDisplacement,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Memory {
    pub mode: AddressMode,
    pub register: Register,
    pub displacement: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DspOpcode(pub u8);
impl DspOpcode {
    pub fn name(self) -> Option<&'static str> {
        DSP_NAMES.get(self.0 as usize).copied()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DspOperandKind {
    Invalid,
    PreDecrement,
    Indirect,
    PostIncrement,
    Indexed,
    Register,
    Immediate,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DspCondition {
    Invalid,
    None,
    True,
    False,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DspOperation {
    pub opcode: DspOpcode,
    pub kinds: [DspOperandKind; 2],
    pub registers: [Register; 6],
    pub condition: DspCondition,
    pub immediate: u8,
    pub width: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(u64),
    Memory(Memory),
    Dsp(DspOperation),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    pub data_width: u8,
    pub operands: Vec<Operand>,
    pub registers_read: Vec<Register>,
    pub registers_written: Vec<Register>,
    pub groups: Vec<u8>,
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        self.size.into()
    }
}

#[derive(Default, Clone, Copy)]
struct RawDsp {
    insn: i64,
    operand: [i64; 2],
    r: [i64; 6],
    cc: i64,
    imm: i64,
    size: i64,
}
impl RawDsp {
    fn lower(self) -> DspOperation {
        let to_kind = |n| match n {
            1 => DspOperandKind::PreDecrement,
            2 => DspOperandKind::Indirect,
            3 => DspOperandKind::PostIncrement,
            4 => DspOperandKind::Indexed,
            5 => DspOperandKind::Register,
            6 => DspOperandKind::Immediate,
            _ => DspOperandKind::Invalid,
        };
        DspOperation {
            opcode: DspOpcode(self.insn as u8),
            kinds: self.operand.map(to_kind),
            registers: self.r.map(|n| Register(n as u16)),
            condition: match self.cc {
                1 => DspCondition::None,
                2 => DspCondition::True,
                3 => DspCondition::False,
                _ => DspCondition::Invalid,
            },
            immediate: self.imm as u8,
            width: self.size as u8,
        }
    }
}
#[derive(Default, Clone, Copy)]
struct Slot {
    plain: Option<Operand>,
    dsp: RawDsp,
}
#[derive(Default)]
struct State {
    opcode: i64,
    size: i64,
    op_count: i64,
    operands: [Slot; 3],
    read: Vec<Register>,
    written: Vec<Register>,
    groups: Vec<u8>,
}
impl State {
    fn regs_read(&mut self, reg: i64) {
        self.read.push(Register(reg as u16));
    }
    fn regs_write(&mut self, reg: i64) {
        self.written.push(Register(reg as u16));
    }
    fn regs_rw(&mut self, direction: i64, reg: i64) {
        if direction == 0 {
            self.regs_read(reg)
        } else {
            self.regs_write(reg)
        }
    }
    fn set_reg_n(&mut self, reg: i64, pos: i64, rw: i64) {
        if let Some(slot) = self.operands.get_mut(pos as usize) {
            slot.plain = Some(Operand::Register(Register(reg as u16)));
        }
        self.regs_rw(rw, reg);
    }
    fn set_reg(&mut self, reg: i64, rw: i64) {
        self.set_reg_n(reg, self.op_count, rw);
        self.op_count += 1;
    }
    fn set_mem_n(&mut self, kind: i64, reg: i64, disp: i64, width: i64, pos: i64) {
        use AddressMode::*;
        let mode = match kind {
            1 => Indirect,
            2 => PostIncrement,
            3 => PreDecrement,
            4 => Displacement,
            5 => IndexedR0,
            6 => GbrDisplacement,
            7 => GbrIndexedR0,
            8 => PcRelative,
            9 => TbrDisplacement,
            _ => return,
        };
        let mem = Memory {
            mode,
            register: Register(reg as u16),
            displacement: disp as u32,
        };
        if let Some(slot) = self.operands.get_mut(pos as usize) {
            slot.plain = Some(Operand::Memory(mem));
        }
        if width > 0 {
            self.size = width;
        }
        match mode {
            PostIncrement | PreDecrement => self.regs_write(reg),
            GbrIndexedR0 => {
                self.read.extend([Register::GBR, Register::R0]);
            }
            IndexedR0 => {
                self.read.extend([Register::R0, mem.register]);
            }
            PcRelative => (),
            _ => self.regs_read(reg),
        }
    }
    fn set_mem(&mut self, kind: i64, reg: i64, disp: i64, width: i64) {
        self.set_mem_n(kind, reg, disp, width, self.op_count);
        self.op_count += 1;
    }
    fn set_imm(&mut self, sign: i64, imm: i64) {
        if let Some(slot) = self.operands.get_mut(self.op_count as usize) {
            slot.plain = Some(Operand::Immediate(
                (if sign != 0 && imm >= 128 {
                    imm - 256
                } else {
                    imm
                }) as u64,
            ));
        }
        self.op_count += 1;
    }
}
fn isalevel(mode: i64) -> i64 {
    (1..=5)
        .find(|bit| mode & (1 << bit) != 0)
        .map_or(1, |bit| bit + 1)
}
fn lookup(table: &[[i64; 4]], no: i64, mode: i64) -> i64 {
    let level = isalevel(mode);
    table
        .iter()
        .find_map(|&[num, value, min, copro]| {
            (num == no
                && level >= min
                && (copro == 0
                    || (copro == 1 && mode & 64 != 0)
                    || (copro == 2 && mode & 128 != 0)))
                .then_some(value)
        })
        .unwrap_or(0)
}
impl Backend for SuperH {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let cut = |needed| DecodeError::Truncated {
            address,
            needed,
            available: bytes.len(),
        };
        let half = |i: usize| -> Result<[u8; 2], DecodeError> {
            bytes
                .get(i..i + 2)
                .and_then(|s| s.try_into().ok())
                .ok_or_else(|| cut(i + 2))
        };
        let big = self.bits >> 31 != 0;
        let mode = self.bits as i64;
        let mut code = u32::from(if big {
            u16::from_be_bytes(half(0)?)
        } else {
            u16::from_le_bytes(half(0)?)
        });
        let mut s = State::default();
        let mut size = 2;
        let pc = address as u32 as i64;
        let extended = if mode & 4 != 0 && (code & 0xf007 == 0x3001 || code & 0xf00e == 0) {
            code = (code << 16) | u32::from(u16::from_be_bytes(half(2)?));
            s.decode_long(i64::from(code), pc) != 0
        } else {
            false
        };
        let ok = if extended {
            size = 4;
            true
        } else if code & 0xf000 == 0xf000 && mode & 128 != 0 {
            match (code >> 10) & 3 {
                0 => s.decode_dsp_d(i64::from(code as u16), mode) != 0,
                1 => s.decode_dsp_s(i64::from(code as u16)) != 0,
                2 => {
                    size = 4;
                    code = if big {
                        (code << 16) | u32::from(u16::from_be_bytes(half(2)?))
                    } else {
                        code | (u32::from(u16::from_le_bytes(half(2)?)) << 16)
                    };
                    s.decode_dsp_p(i64::from(code), mode) != 0
                }
                _ => false,
            }
        } else {
            (code & 0xf000 != 0xf000 || mode & 64 != 0)
                && program::scalar(&mut s, i64::from(code), pc, mode)
        };
        if !ok || s.op_count > 3 {
            return Err(DecodeError::Invalid { address });
        }
        let id = InstructionId(s.opcode as u16);
        let operands = s.operands[..s.op_count as usize]
            .iter()
            .map(|o| {
                if id == InstructionId::DSP {
                    Some(Operand::Dsp(o.dsp.lower()))
                } else {
                    o.plain
                }
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(DecodeError::Invalid { address })?;
        Ok(Instruction {
            address,
            size,
            id,
            data_width: s.size as u8,
            operands,
            registers_read: s.read,
            registers_written: s.written,
            groups: s.groups,
        })
    }
}
