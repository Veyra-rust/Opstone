//! MIPS and microMIPS as implemented by the stable Capstone 5.0.9 decoder.
use crate::assembly::AssemblyPart;
use crate::tablegen::legacy::{Cond, Raw};
use crate::{tablegen, Backend, DecodeError, Endian, InstructionSize};
use std::fmt::{self, Write};
#[path = "data/classes.rs"]
mod classes;
#[path = "data/ids.rs"]
mod ids;
mod operands;
#[path = "data/recipes.rs"]
mod recipes;
#[path = "data/writer.rs"]
mod writer;
use classes::Helper;
type Step = (Helper, &'static [(u8, u8, u8)]);

/// Instruction-set selection uses the same independent bits as the stable C API.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Mode(u8);
impl Mode {
    pub const MIPS32: Self = Self(4);
    pub const MIPS64: Self = Self(8);
    pub const MICRO: Self = Self(16);
    pub const MIPS3: Self = Self(32);
    pub const MIPS32R6: Self = Self(64);
    pub const MIPS2: Self = Self(128);
    pub const fn from_bits(bits: u32) -> Option<Self> {
        if bits & !0xfc == 0 {
            Some(Self(bits as u8))
        } else {
            None
        }
    }
    fn has(self, f: Self) -> bool {
        self.0 & f.0 != 0
    }
    fn predicates(self) -> u64 {
        // getFeatureBits initially enables all features except MIPS I and microMIPS.
        let mut bits = !(1 << 8 | 1 << 7);
        if self.has(Self::MIPS32) {
            bits &= !(1 << 18 | 1 << 3 | 1 << 25 | 1 << 23 | 1 << 28);
        } else if self.has(Self::MIPS64) {
            bits &= !(1 << 18 | 1 << 23 | 1 << 28);
        } else if self.has(Self::MIPS32R6) {
            bits &= !(1 << 18 | 1 << 3 | 1 << 28 | 1 << 25);
        }
        if self.has(Self::MICRO) {
            bits = (bits | 1 << 7) & !(1 << 15 | 1 << 9);
        }
        bits
    }
}
impl std::ops::BitOr for Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Mips {
    pub mode: Mode,
    pub endian: Endian,
}
impl Mips {
    pub const fn new(mode: Mode, endian: Endian) -> Self {
        Self { mode, endian }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct InstructionId(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Register(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Group(pub u8);
fn table_name(table: &[&'static str], id: usize) -> Option<&'static str> {
    table.get(id).copied().filter(|s| !s.is_empty())
}
impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        table_name(ids::INS, self.0.into())
    }
}
impl Register {
    pub fn name(self) -> Option<&'static str> {
        table_name(ids::REG, self.0.into())
    }
}
impl Group {
    pub fn name(self) -> Option<&'static str> {
        table_name(ids::GRP, self.0.into())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(i64),
    Memory { base: Register, displacement: i64 },
}
impl Raw {
    fn public(self) -> Operand {
        match self {
            Self::Reg(r) => Operand::Register(public(r)),
            Self::Imm(n) => Operand::Immediate(n),
        }
    }
    fn mips_part(self) -> AssemblyPart {
        match self {
            Self::Reg(r) => AssemblyPart::Register {
                prefix: '$',
                name: classes::RAW_NAMES.get(r as usize).copied().unwrap_or(""),
            },
            Self::Imm(n) => AssemblyPart::Integer(n),
        }
    }
}
fn public(r: u16) -> Register {
    Register(classes::PUBLIC_REG.get(r as usize).copied().unwrap_or(0))
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Piece {
    Operand(u8),
    UnsignedImm(u8),
    UnsignedImm8(u8),
    MemOperand(u8),
    MemOperandEA(u8),
    RegisterList(u8),
    RegisterPair(u8),
    Text(&'static str),
}
#[derive(Debug, Eq, PartialEq)]
struct Layout(&'static str, &'static [Piece]);
#[derive(Debug, Eq, PartialEq)]
struct Alias(&'static [Cond], Layout, u16, &'static [u8]);
#[derive(Debug, Eq, PartialEq)]
struct Desc(
    &'static str,
    u16,
    &'static [u16],
    &'static [u16],
    &'static [u8],
    Layout,
    &'static [Alias],
);
fn raw(uid: u16) -> &'static Desc {
    &writer::OPS[usize::from(uid)]
}
const FCC: [&str; 16] = [
    "f", "un", "eq", "ueq", "olt", "ult", "ole", "ule", "sf", "ngle", "seq", "ngl", "lt", "nge",
    "le", "ngt",
];
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AliasStyle {
    None,
    Generated,
    Manual,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub id: InstructionId,
    pub size: u8,
    pub address: u64,
    pub operands: Vec<Operand>,
    uid: u16,
    layout: &'static Layout,
    pub alias_style: AliasStyle,
    mnemonic: std::borrow::Cow<'static, str>,
    raw: Vec<Raw>,
}
impl Instruction {
    pub fn mnemonic(&self) -> &str {
        &self.mnemonic
    }
    pub fn encoding_name(&self) -> &'static str {
        raw(self.uid).0
    }
    pub fn implicit_reads(&self) -> impl Iterator<Item = Register> + '_ {
        raw(self.uid).2.iter().copied().map(Register)
    }
    pub fn implicit_writes(&self) -> impl Iterator<Item = Register> + '_ {
        raw(self.uid).3.iter().copied().map(Register)
    }
    pub fn groups(&self) -> impl Iterator<Item = Group> + '_ {
        raw(self.uid).4.iter().copied().map(Group)
    }
    fn memory(&self, i: u8) -> Option<(u16, i64)> {
        let idx = if matches!(
            self.encoding_name(),
            "LWM16_MM" | "SWM16_MM" | "SWM32_MM" | "LWM32_MM"
        ) {
            self.raw.len().checked_sub(2)?
        } else {
            usize::from(i)
        };
        Some((self.raw.get(idx)?.reg()?, self.raw.get(idx + 1)?.imm()?))
    }
    fn list(&self, i: u8) -> &[Raw] {
        self.raw
            .get(usize::from(i)..self.raw.len().saturating_sub(2))
            .unwrap_or(&[])
    }
    fn detail(&self) -> Option<Vec<Operand>> {
        let mut out = Vec::new();
        for p in self.layout.1 {
            match *p {
                Piece::Text(_) | Piece::RegisterPair(_) => {}
                Piece::RegisterList(i) => {
                    for v in self.list(i) {
                        out.push(Operand::Register(Register(v.reg()?)));
                    }
                }
                Piece::MemOperand(i) => {
                    let (r, n) = self.memory(i)?;
                    out.push(Operand::Memory {
                        base: public(r),
                        displacement: n,
                    });
                }
                Piece::MemOperandEA(i) => {
                    out.push(self.raw.get(i as usize)?.public());
                    out.push(self.raw.get(i as usize + 1)?.public());
                }
                Piece::Operand(i) => out.push(self.raw.get(i as usize)?.public()),
                Piece::UnsignedImm(i) | Piece::UnsignedImm8(i) => {
                    let v = *self.raw.get(i as usize)?;
                    out.push(match v {
                        Raw::Imm(n) if matches!(p, Piece::UnsignedImm8(_)) => {
                            Operand::Immediate(n as u8 as i64)
                        }
                        Raw::Imm(n) => Operand::Immediate(n as u16 as i64),
                        _ => v.public(),
                    });
                }
            }
        }
        Some(out)
    }
    /// Original 5.0.9 alias template used by the custom-allocator C adapter.
    #[doc(hidden)]
    pub fn capstone5_alias_template(&self) -> Option<&'static [u8]> {
        raw(self.uid)
            .6
            .iter()
            .find(|a| std::ptr::eq(&a.1, self.layout))
            .map(|a| a.3)
    }
    pub fn write_operands(&self, w: &mut impl Write) -> fmt::Result {
        self.visit_operands(|p| p.write(w))
    }
    pub fn visit_operands(&self, mut emit: impl FnMut(AssemblyPart) -> fmt::Result) -> fmt::Result {
        let at = |i: u8| self.raw.get(i as usize).copied().ok_or(fmt::Error);
        for p in self.layout.1 {
            match *p {
                Piece::Text(s) => emit(if self.alias_style == AliasStyle::Generated {
                    AssemblyPart::AliasLiteral(s)
                } else {
                    AssemblyPart::Literal(s)
                })?,
                Piece::Operand(i) | Piece::UnsignedImm(i) | Piece::RegisterPair(i) => {
                    emit(at(i)?.mips_part())?
                }
                Piece::UnsignedImm8(i) => match at(i)? {
                    Raw::Imm(n) => emit(AssemblyPart::UnsignedByte(n as u8))?,
                    r => emit(r.mips_part())?,
                },
                Piece::RegisterList(i) => {
                    for (idx, r) in self.list(i).iter().enumerate() {
                        if idx > 0 {
                            emit(AssemblyPart::Literal(", "))?;
                        }
                        emit(r.mips_part())?;
                    }
                }
                Piece::MemOperand(i) => {
                    let (r, n) = self.memory(i).ok_or(fmt::Error)?;
                    if n != 0 {
                        emit(AssemblyPart::Integer(n))?;
                    }
                    emit(AssemblyPart::Literal("("))?;
                    emit(Raw::Reg(r).mips_part())?;
                    emit(AssemblyPart::Literal(")"))?;
                }
                Piece::MemOperandEA(i) => {
                    emit(at(i)?.mips_part())?;
                    emit(AssemblyPart::Literal(", "))?;
                    emit(at(i + 1)?.mips_part())?;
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
        if !self.layout.1.is_empty() {
            f.write_str(" ")?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
impl Backend for Mips {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let truncated = |needed| DecodeError::Truncated {
            address,
            needed,
            available: bytes.len(),
        };
        let half = |p: [u8; 2]| match self.endian {
            Endian::Big => u16::from_be_bytes(p),
            Endian::Little => u16::from_le_bytes(p),
        };
        let features = self.mode.predicates();
        let wide = self.mode.has(Mode::MIPS64);
        let run = |table: &[u8], word: u32| {
            tablegen::traverse(
                table,
                word,
                |i| {
                    let (n, d) = classes::PREDICATES[i as usize];
                    features & (n | d) == n
                },
                |uid, recipe, soft| {
                    if soft {
                        None
                    } else {
                        operands::decode(word, address, wide, uid, recipe)
                    }
                },
            )
        };
        let micro = self.mode.has(Mode::MICRO);
        let short = if micro {
            let w = half(*bytes.first_chunk().ok_or_else(|| truncated(2))?);
            run(include_bytes!("data/MicroMips16.bin"), w.into())
        } else {
            None
        };
        let (size, (uid, values)) = if let Some(decoded) = short {
            (2, decoded)
        } else {
            let b = *bytes.first_chunk().ok_or_else(|| truncated(4))?;
            let found = if micro {
                run(
                    include_bytes!("data/MicroMips32.bin"),
                    (u32::from(half([b[0], b[1]])) << 16) | u32::from(half([b[2], b[3]])),
                )
            } else {
                let w = match self.endian {
                    Endian::Big => u32::from_be_bytes(b),
                    Endian::Little => u32::from_le_bytes(b),
                };
                let r6 = self.mode.has(Mode::MIPS32R6);
                let tables: &[(bool, &[u8])] = &[
                    (
                        self.mode.has(Mode::MIPS2) && !self.mode.has(Mode::MIPS3),
                        include_bytes!("data/COP3_32.bin"),
                    ),
                    (r6 && wide, include_bytes!("data/Mips32r6_64r6_GP6432.bin")),
                    (r6, include_bytes!("data/Mips32r6_64r632.bin")),
                    (wide, include_bytes!("data/Mips6432.bin")),
                    (true, include_bytes!("data/Mips32.bin")),
                ];
                tables
                    .iter()
                    .filter(|(enabled, _)| *enabled)
                    .find_map(|(_, t)| run(t, w))
            };
            (4, found.ok_or(DecodeError::Invalid { address })?)
        };
        let desc = raw(uid);
        let (layout, id, alias_style) = desc
            .6
            .iter()
            .enumerate()
            .find(|(_, a)| a.0.iter().all(|c| c.matches(&values)))
            .map_or((&desc.5, desc.1, AliasStyle::None), |(index, a)| {
                let manual = writer::MANUAL_FROM
                    .binary_search_by_key(&uid, |&(id, _)| id)
                    .is_ok_and(|i| index >= writer::MANUAL_FROM[i].1);
                (
                    &a.1,
                    a.2,
                    if manual {
                        AliasStyle::Manual
                    } else {
                        AliasStyle::Generated
                    },
                )
            });
        let mut mnemonic = std::borrow::Cow::Borrowed(layout.0);
        if layout.0.contains("@FCCOperand_2@") {
            let c = values
                .get(2)
                .and_then(|v| v.imm())
                .ok_or(DecodeError::Invalid { address })?;
            mnemonic = layout
                .0
                .replace("@FCCOperand_2@", FCC[(c & 15) as usize])
                .into();
        }
        let mut record = Instruction {
            id: InstructionId(id),
            size,
            address,
            operands: Vec::new(),
            uid,
            layout,
            alias_style,
            mnemonic,
            raw: values,
        };
        record.operands = record.detail().ok_or(DecodeError::Unsupported {
            address,
            opcode: desc.0,
        })?;
        Ok(record)
    }
}
