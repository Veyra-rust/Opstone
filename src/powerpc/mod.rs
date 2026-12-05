//! PowerPC and its QPX and paired-single extensions from Capstone 5.0.9.
use crate::{
    tablegen::{
        self,
        legacy::{number, Cond, Raw},
    },
    Backend, DecodeError, Endian, InstructionSize,
};
use std::{
    borrow::Cow,
    fmt::{self, Write},
};
#[path = "data/classes.rs"]
mod classes;
mod decode;
mod format;
#[path = "data/ids.rs"]
mod ids;
#[path = "data/recipes.rs"]
mod recipes;
#[path = "data/writer.rs"]
mod writer;
use classes::Helper;
type Step = (Helper, &'static [(u8, u8, u8)]);
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct Mode(u8);
impl Mode {
    pub const PPC32: Self = Self(4);
    pub const PPC64: Self = Self(8);
    pub const QPX: Self = Self(16);
    pub const PAIRED_SINGLE: Self = Self(128);
    pub const fn from_bits(bits: u32) -> Option<Self> {
        if bits & !0x9c == 0 {
            Some(Self(bits as u8))
        } else {
            None
        }
    }
}
impl std::ops::BitOr for Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum Syntax {
    #[default]
    RegisterNames,
    Numeric,
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct PowerPc {
    pub mode: Mode,
    pub endian: Endian,
}
impl PowerPc {
    pub const fn new(mode: Mode, endian: Endian) -> Self {
        Self { mode, endian }
    }
}
#[derive(Copy, Clone, Debug, Hash, Eq, PartialEq)]
pub struct Register(pub u16);
#[derive(Copy, Clone, Debug, Hash, Eq, PartialEq)]
pub struct InstructionId(pub u16);
#[derive(Copy, Clone, Debug, Hash, Eq, PartialEq)]
pub struct Group(pub u8);
fn name(ns: &[&'static str], id: usize) -> Option<&'static str> {
    ns.get(id).copied().filter(|v| !v.is_empty())
}
impl Register {
    pub fn name(self) -> Option<&'static str> {
        name(ids::REG, self.0 as usize)
    }
}
impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        name(ids::INS, self.0 as usize)
    }
}
impl Group {
    pub fn name(self) -> Option<&'static str> {
        name(ids::GRP, self.0 as usize)
    }
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(i64),
    Memory { base: Register, displacement: i32 },
}
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Piece {
    AbsBranchOperand(u8),
    BranchOperand(u8),
    FixedImm(u32),
    MemRegImm(u8),
    MemRegReg(u8),
    Operand(u8),
    PSMemRegImm(u8),
    Predreg(u8),
    S16ImmOperand(u8),
    S5ImmOperand(u8),
    TLSCall(u8),
    Text(&'static str),
    U10ImmOperand(u8),
    U12ImmOperand(u8),
    U16ImmOperand(u8),
    U1ImmOperand(u8),
    U2ImmOperand(u8),
    U3ImmOperand(u8),
    U4ImmOperand(u8),
    U5ImmOperand(u8),
    U6ImmOperand(u8),
    U7ImmOperand(u8),
    U8ImmOperand(u8),
    crbitm(u8),
}
#[derive(Debug, Eq, PartialEq)]
struct Layout(&'static str, &'static [Piece]);
#[derive(Debug, Eq, PartialEq)]
struct Alias(&'static [Cond], Layout, u16, u16);
#[derive(Debug, Eq, PartialEq)]
struct Desc(
    &'static str,
    u16,
    &'static [u16],
    &'static [u16],
    &'static [u8],
    bool,
    Layout,
    &'static [Alias],
);
#[derive(Clone, Debug, Eq, PartialEq)]
enum Atom {
    Text(&'static str),
    Reg(u16),
    Int(i64),
    Uint(u64),
    Cr {
        number: u8,
        bit: Option<&'static str>,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: InstructionId,
    pub operands: Vec<Operand>,
    pub branch_condition: u16,
    pub branch_hint: u8,
    pub updates_cr0: bool,
    desc: &'static Desc,
    mnemonic: Cow<'static, str>,
    atoms: Vec<Atom>,
}
impl Instruction {
    pub fn mnemonic(&self) -> &str {
        &self.mnemonic
    }
    pub fn encoding_name(&self) -> &'static str {
        self.desc.0
    }
    pub fn implicit_reads(&self) -> impl Iterator<Item = Register> + '_ {
        self.desc.2.iter().copied().map(Register)
    }
    pub fn implicit_writes(&self) -> impl Iterator<Item = Register> + '_ {
        self.desc.3.iter().copied().map(Register)
    }
    pub fn groups(&self) -> impl Iterator<Item = Group> + '_ {
        self.desc.4.iter().copied().map(Group)
    }
    pub fn write_operands(&self, w: &mut impl Write, syntax: Syntax) -> fmt::Result {
        for a in &self.atoms {
            match *a {
                Atom::Text(s) => w.write_str(s)?,
                Atom::Int(n) => number(n, w)?,
                Atom::Uint(n) if n <= 9 => write!(w, "{n}")?,
                Atom::Uint(n) => write!(w, "{n:#x}")?,
                Atom::Reg(id) => {
                    let mut s = classes::RAW_NAMES[id as usize];
                    if syntax == Syntax::Numeric {
                        if s.starts_with(['r', 'f', 'q', 'v']) {
                            s = if s.as_bytes().get(1) == Some(&b's') {
                                &s[2..]
                            } else {
                                &s[1..]
                            };
                        } else if let Some(r) = s.strip_prefix("cr") {
                            s = if r.len() > 2 { &r[..r.len() - 2] } else { r };
                        }
                    }
                    w.write_str(s)?;
                }
                Atom::Cr { number, bit: None } => write!(w, "cr{number}")?,
                Atom::Cr {
                    number,
                    bit: Some(bit),
                } => {
                    if number > 0 {
                        write!(w, "4*cr{number}+")?;
                    }
                    w.write_str(bit)?;
                }
            }
        }
        Ok(())
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic())?;
        if !self.atoms.is_empty() {
            f.write_char(' ')?;
            self.write_operands(f, Syntax::RegisterNames)?;
        }
        Ok(())
    }
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        4
    }
}
impl Backend for PowerPc {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let b = *bytes.first_chunk().ok_or(DecodeError::Truncated {
            address,
            needed: 4,
            available: bytes.len(),
        })?;
        let w = match self.endian {
            Endian::Big => u32::from_be_bytes(b),
            Endian::Little => u32::from_le_bytes(b),
        };
        let lookup = |table: &[u8]| {
            tablegen::traverse(
                table,
                w,
                |_| false,
                |op, r, soft| {
                    if soft {
                        None
                    } else {
                        Some((op, decode::values(w, op, r)?))
                    }
                },
            )
        };
        let ext = if self.mode.0 & 16 != 0 {
            lookup(include_bytes!("data/QPX32.bin"))
        } else if self.mode.0 & 128 != 0 {
            lookup(include_bytes!("data/PS32.bin"))
        } else {
            None
        };
        let (op, vals) = ext
            .or_else(|| lookup(include_bytes!("data/32.bin")))
            .ok_or(DecodeError::Invalid { address })?;
        format::instruction(op, vals, address).ok_or(DecodeError::Unsupported {
            address,
            opcode: writer::OPS[op as usize].0,
        })
    }
}
