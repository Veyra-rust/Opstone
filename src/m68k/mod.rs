//! Motorola 68000–68060, using Capstone 5.0.9's CPU profiles and public IDs.
use crate::{Backend, DecodeError, InstructionSize};
use std::fmt;
#[allow(dead_code)]
#[rustfmt::skip]
mod data {pub(super) mod names; pub(super) mod constants;}
#[allow(clippy::all, unused, non_upper_case_globals, non_snake_case)]
#[rustfmt::skip]
#[path="data/recipes.rs"] mod recipes;
mod display;
pub use display::write_register_mask;
use data::constants::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cpu {
    M68000,
    M68010,
    M68020,
    M68030,
    M68040,
    M68060,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct M68k(pub Cpu);
impl Cpu {
    /// Select the most recent requested CPU, matching the stable mode-bit precedence.
    pub fn from_mode(bits: u32) -> Self {
        match bits & 0x7e {
            64.. => Self::M68060,
            32.. => Self::M68040,
            16.. => Self::M68030,
            8.. => Self::M68020,
            4.. => Self::M68010,
            _ => Self::M68000,
        }
    }
    fn flag(self) -> i64 {
        match self {
            Self::M68000 => 1,
            Self::M68010 => 2,
            Self::M68020 => 4,
            Self::M68030 => 8,
            _ => 16,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Register(pub u16);
impl Register {
    pub fn name(self) -> Option<&'static str> {
        data::names::REG.get(usize::from(self.0)).copied()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstructionId(pub u16);
impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        data::names::INS.get(usize::from(self.0)).copied()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct SlotMem {
    base_reg: i64,
    index_reg: i64,
    in_disp: i64,
    out_disp: i64,
    disp: i64,
    scale: i64,
    index_size: i64,
    bitfield: i64,
    width: i64,
    offset: i64,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct SlotBranch {
    disp: i64,
    disp_size: i64,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Slot {
    kind: i64,
    address_mode: i64,
    payload: i64,
    register_bits: i64,
    mem: SlotMem,
    branch: SlotBranch,
}
impl Slot {
    fn set_reg(&mut self, reg: i64) {
        self.payload = (self.payload & !0xffffffff) | (reg as u32 as i64);
    }
    fn set_second(&mut self, reg: i64) {
        self.payload = (self.payload & 0xffffffff) | (reg << 32);
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Memory {
    pub base: Register,
    pub index: Register,
    pub inner_displacement: u32,
    pub outer_displacement: u32,
    pub displacement: i16,
    pub scale: u8,
    pub index_long: bool,
    pub bitfield: bool,
    pub width: u8,
    pub offset: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Value {
    Invalid,
    Register(Register),
    Immediate(u64),
    Memory,
    Float32(u32),
    Float64(u64),
    RegisterMask(u32),
    RegisterPair(Register, Register),
    Branch { displacement: i32, width: u8 },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Operand {
    pub value: Value,
    pub address_mode: u8,
    pub memory: Memory,
    /// Encoded address or register for the direct/absolute memory modes.
    pub encoded_value: u64,
    pub register_mask: u32,
}
impl From<Slot> for Operand {
    fn from(s: Slot) -> Self {
        let mem = s.mem;
        let reg = Register(s.payload as u16);
        let value = match s.kind {
            M68K_OP_REG => Value::Register(reg),
            M68K_OP_IMM => Value::Immediate(s.payload as u64),
            M68K_OP_MEM => Value::Memory,
            M68K_OP_FP_SINGLE => Value::Float32(s.payload as u32),
            M68K_OP_FP_DOUBLE => Value::Float64(s.payload as u64),
            M68K_OP_REG_BITS => Value::RegisterMask(s.register_bits as u32),
            M68K_OP_REG_PAIR => Value::RegisterPair(reg, Register((s.payload >> 32) as u16)),
            M68K_OP_BR_DISP => Value::Branch {
                displacement: s.branch.disp as i32,
                width: s.branch.disp_size as u8,
            },
            _ => Value::Invalid,
        };
        Self {
            value,
            address_mode: s.address_mode as u8,
            encoded_value: s.payload as u64,
            register_mask: s.register_bits as u32,
            memory: Memory {
                base: Register(mem.base_reg as u16),
                index: Register(mem.index_reg as u16),
                inner_displacement: mem.in_disp as u32,
                outer_displacement: mem.out_disp as u32,
                displacement: mem.disp as i16,
                scale: mem.scale as u8,
                index_long: mem.index_size != 0,
                bitfield: mem.bitfield != 0,
                width: mem.width as u8,
                offset: mem.offset as u8,
            },
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    /// Stable width domain: 1 for the integer CPU and 2 for floating point.
    pub size_kind: u8,
    pub operand_width: u8,
    pub operands: Vec<Operand>,
    pub registers_read: Vec<Register>,
    pub registers_written: Vec<Register>,
    pub groups: Vec<u8>,
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        usize::from(self.size)
    }
}
struct State<'a> {
    bytes: &'a [u8],
    pc: i64,
    ir: i64,
    id: i64,
    op_count: i64,
    size_kind: i64,
    width: i64,
    cpu: i64,
    ops: [Slot; 4],
    groups: Vec<u8>,
    mask: u16,
    expected: u16,
}
impl State<'_> {
    // A short extension read supplies the entire 5.0.9 sentinel word.
    fn peek(&self, bits: u32) -> i64 {
        let n = (bits.max(16) / 8) as usize;
        let offset = self.pc as usize;
        let mut v = 0u64;
        if let Some(bytes) = self.bytes.get(offset..offset + n) {
            for b in bytes {
                v = (v << 8) | u64::from(*b);
            }
        } else {
            for _ in 0..n {
                v = (v << 8) | 0xaa;
            }
        }
        (if bits == 8 { v & 255 } else { v }) as i64
    }
    fn read(&mut self, bits: u32) -> i64 {
        let v = self.peek(bits);
        self.pc += i64::from(bits.max(16) / 8);
        v
    }
    fn valid(&mut self, second: i64) -> bool {
        if second as u16 & self.mask != self.expected {
            self.init(M68K_INS_INVALID, 1, 0);
            self.ops[0].kind = M68K_OP_IMM;
            self.ops[0].address_mode = M68K_AM_IMMEDIATE;
            self.ops[0].payload = self.ir;
            false
        } else {
            true
        }
    }
    fn init(&mut self, id: i64, count: i64, width: i64) {
        self.id = id;
        self.op_count = count;
        self.width = width;
        self.size_kind = 1;
    }
}
fn register_access(ops: &[Operand]) -> (Vec<Register>, Vec<Register>) {
    let mut read = Vec::new();
    let mut written = Vec::new();
    let mut add = |r: Register, write: bool| {
        let out = if write { &mut written } else { &mut read };
        if r.0 != 0 && !out.contains(&r) {
            out.push(r);
        }
    };
    for (idx, op) in ops.iter().enumerate() {
        let write = ops.len() == 1 || idx > 0;
        match op.value {
            Value::Register(r) => add(r, write),
            Value::RegisterMask(mask) => {
                for bit in 0..24 {
                    if mask & (1 << bit) != 0 {
                        add(Register(bit + 1), write);
                    }
                }
            }
            Value::RegisterPair(a, b) => {
                add(a, write);
                add(b, write);
            }
            Value::Memory => match i64::from(op.address_mode) {
                M68K_AM_REG_DIRECT_ADDR | M68K_AM_REG_DIRECT_DATA => {
                    add(Register(op.encoded_value as u16), write)
                }
                M68K_AM_REGI_ADDR_POST_INC | M68K_AM_REGI_ADDR_PRE_DEC => {
                    add(Register(op.encoded_value as u16), true)
                }
                M68K_AM_REGI_ADDR | M68K_AM_REGI_ADDR_DISP => {
                    add(Register(op.encoded_value as u16), false)
                }
                M68K_AM_AREGI_INDEX_8_BIT_DISP
                | M68K_AM_AREGI_INDEX_BASE_DISP
                | M68K_AM_MEMI_POST_INDEX
                | M68K_AM_MEMI_PRE_INDEX
                | M68K_AM_PCI_INDEX_8_BIT_DISP
                | M68K_AM_PCI_INDEX_BASE_DISP
                | M68K_AM_PC_MEMI_PRE_INDEX
                | M68K_AM_PC_MEMI_POST_INDEX => {
                    add(op.memory.index, false);
                    add(op.memory.base, false);
                }
                _ => {}
            },
            _ => {}
        }
    }
    read.truncate(20);
    written.truncate(20);
    (read, written)
}
impl Backend for M68k {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let [a, b, ..] = bytes else {
            return Err(DecodeError::Truncated {
                address,
                needed: 2,
                available: bytes.len(),
            });
        };
        let word = u16::from_be_bytes([*a, *b]);
        let start = usize::from(word) * 6;
        let [r0, r1, m0, m1, e0, e1] = include_bytes!("data/primary.bin")[start..start + 6] else {
            unreachable!()
        };
        let recipe = u16::from_le_bytes([r0, r1]);
        let mask = u16::from_le_bytes([m0, m1]);
        let expected = u16::from_le_bytes([e0, e1]);
        let mut state = State {
            bytes,
            pc: 0,
            ir: i64::from(word),
            id: 0,
            op_count: 0,
            size_kind: 1,
            width: 0,
            cpu: self.0.flag(),
            ops: [Slot {
                kind: M68K_OP_REG,
                ..Default::default()
            }; 4],
            groups: Vec::new(),
            mask,
            expected,
        };
        if recipe == INVALID_RECIPE || !state.valid(state.peek(32) & 0xffff) {
            return Err(DecodeError::Invalid { address });
        }
        state.pc = 2;
        state.execute(recipe);
        let operands: Vec<Operand> = state.ops[..state.op_count as usize]
            .iter()
            .copied()
            .map(Operand::from)
            .collect();
        let (registers_read, registers_written) = register_access(&operands);
        Ok(Instruction {
            address,
            size: (state.pc as usize).min(bytes.len()) as u8,
            id: InstructionId(state.id as u16),
            size_kind: state.size_kind as u8,
            operand_width: state.width as u8,
            operands,
            registers_read,
            registers_written,
            groups: state.groups,
        })
    }
}
