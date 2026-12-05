//! Fixed-width, big-endian SPARC V8/V9 decoding as implemented in Capstone 5.0.9.
use crate::assembly::AssemblyPart;
use crate::{
    tablegen::{
        self,
        legacy::{Cond, Raw},
    },
    Backend, DecodeError, InstructionSize,
};
use std::{
    borrow::Cow,
    fmt::{self, Write},
};
#[path = "data/classes.rs"]
mod classes;
#[path = "data/ids.rs"]
mod ids;
#[path = "data/recipes.rs"]
mod recipes;
#[path = "data/writer.rs"]
mod writer;
use classes::Helper;
type Step = (Helper, &'static [(u8, u8, u8)]);
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Mode {
    #[default]
    V8,
    V9,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Sparc {
    pub mode: Mode,
}
impl Sparc {
    pub const fn new(mode: Mode) -> Self {
        Self { mode }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct InstructionId(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Register(pub u8);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Group(pub u8);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct ConditionCode(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Hint(pub u8);
impl Hint {
    pub const ANNUL: Self = Self(1);
    pub const PREDICT_TAKEN: Self = Self(2);
    pub const PREDICT_NOT_TAKEN: Self = Self(4);
}
impl ConditionCode {
    pub fn name(self) -> Option<&'static str> {
        self.0
            .checked_sub(256)
            .and_then(|n| classes::CC_NAMES.get(n as usize))
            .copied()
    }
}
fn name(ns: &[&'static str], n: usize) -> Option<&'static str> {
    ns.get(n).copied().filter(|s| !s.is_empty())
}
impl InstructionId {
    pub fn name(self) -> Option<&'static str> {
        name(ids::INS, self.0 as usize)
    }
}
impl Register {
    pub fn name(self) -> Option<&'static str> {
        name(ids::REG, self.0 as usize)
    }
}
impl Group {
    pub fn name(self) -> Option<&'static str> {
        name(ids::GRP, self.0 as usize)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operand {
    Register(Register),
    Immediate(i64),
    Memory {
        base: Register,
        index: Option<Register>,
        displacement: i32,
    },
}
#[derive(Debug, Eq, PartialEq)]
enum Piece {
    Text(&'static str),
    Fixed(u8),
    Operand(u8),
    Memory(u8),
    Arith(u8),
}
#[derive(Debug, Eq, PartialEq)]
struct Layout(&'static str, &'static [Piece], i8, u8);
#[derive(Debug, Eq, PartialEq)]
struct Alias(&'static [Cond], Layout, u16, u16, u8, &'static [u8]);
#[derive(Debug, Eq, PartialEq)]
struct Desc(
    &'static str,
    u16,
    &'static [u8],
    &'static [u8],
    &'static [u8],
    u8,
    Layout,
    &'static [Alias],
);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub id: InstructionId,
    pub address: u64,
    pub size: u8,
    pub cc: ConditionCode,
    pub hint: Hint,
    pub operands: Vec<Operand>,
    desc: &'static Desc,
    raw: Vec<Raw>,
    layout: &'static Layout,
    mnemonic: Cow<'static, str>,
}

fn bits(v: u32, start: u8, n: u8) -> u32 {
    (v >> start) & (u32::MAX >> (32 - n))
}
fn sign(n: u32, b: u8) -> i64 {
    ((n << (32 - b)) as i32 >> (32 - b)) as i64
}
fn reg(cl: &[u16], n: u32) -> Option<Raw> {
    cl.get(n as usize)
        .copied()
        .filter(|v| *v != 0)
        .map(Raw::Reg)
}
fn extract(word: u32, program: &[Step]) -> Option<Vec<Raw>> {
    use classes::*;
    let mut out = Vec::new();
    for &(h, fields) in program {
        let v = if fields.is_empty() {
            word
        } else {
            fields
                .iter()
                .fold(0, |a, &(s, n, t)| a | (bits(word, s, n) << t))
        };
        use Helper::*;
        let op = match h {
            IntRegsRegisterClass | I64RegsRegisterClass => reg(INT, v)?,
            FPRegsRegisterClass => reg(FP, v)?,
            DFPRegsRegisterClass => reg(DFP, v)?,
            QFPRegsRegisterClass => reg(QFP, v)?,
            FCCRegsRegisterClass => reg(FCC, v)?,
            Imm => Raw::Imm(v.into()),
            SIMM13 => Raw::Imm(sign(v, 13)),
            Call => Raw::Imm(((v & 0x3fff_ffff) << 2) as i32 as i64),
            _ => {
                let cl = match h {
                    LoadFP | StoreFP => FP,
                    LoadDFP | StoreDFP => DFP,
                    LoadQFP | StoreQFP => QFP,
                    _ => INT,
                };
                let rd = reg(cl, bits(v, 25, 5))?;
                let rs1 = reg(INT, bits(v, 14, 5))?;
                let rs2 = if v & (1 << 13) != 0 {
                    Raw::Imm(sign(v, 13))
                } else {
                    reg(INT, v & 31)?
                };
                match h {
                    Return => out.extend([rs1, rs2]),
                    StoreInt | StoreFP | StoreDFP | StoreQFP => out.extend([rs1, rs2, rd]),
                    _ => out.extend([rd, rs1, rs2]),
                };
                continue;
            }
        };
        out.push(op);
    }
    Some(out)
}

fn chosen(desc: &'static Desc, values: &[Raw], mode: Mode) -> (&'static Layout, u16, u16, u8) {
    // RDY's decode leaf has an empty operand program. The pinned writer
    // emits the literal register and comma, then ignores the absent operand.
    if desc.0 == "RDY" && values.is_empty() {
        return (
            &Layout("rd", &[Piece::Text("%y, ")], -1, 0),
            desc.1,
            0,
            desc.5,
        );
    }
    if let Some(a) = desc
        .7
        .iter()
        .find(|a| a.0.iter().all(|c| c.matches(values)))
    {
        return (&a.1, a.2, a.3, a.4);
    }
    const RET: Layout = Layout("ret", &[], -1, 0);
    const RETL: Layout = Layout("retl", &[], -1, 0);
    const JMP: Layout = Layout("jmp", &[Piece::Memory(1)], -1, 0);
    const CALL: Layout = Layout("call", &[Piece::Memory(1)], -1, 0);
    if matches!(desc.0, "JMPLrr" | "JMPLri") {
        if let [Raw::Reg(dst), Raw::Reg(base), off] = values {
            if *dst == classes::REG_G0 {
                if *off == Raw::Imm(8) {
                    if *base == classes::REG_I7 {
                        return (&RET, InstructionId::RET.0, 0, 0);
                    }
                    if *base == classes::REG_O7 {
                        return (&RETL, InstructionId::RETL.0, 0, 0);
                    }
                }
                return (&JMP, InstructionId::JMP.0, 0, 0);
            }
            if *dst == classes::REG_O7 {
                return (&CALL, InstructionId::CALL.0, 0, 0);
            }
        }
    }
    if mode == Mode::V8 && values.first() == Some(&Raw::Reg(classes::REG_FCC0)) {
        macro_rules! legacy {
            ($n:literal) => {
                &Layout(
                    $n,
                    &[Piece::Operand(1), Piece::Text(", "), Piece::Operand(2)],
                    -1,
                    0,
                )
            };
        }
        let layout = match desc.0 {
            "V9FCMPS" => legacy!("fcmps"),
            "V9FCMPD" => legacy!("fcmpd"),
            "V9FCMPQ" => legacy!("fcmpq"),
            "V9FCMPES" => legacy!("fcmpes"),
            "V9FCMPED" => legacy!("fcmped"),
            "V9FCMPEQ" => legacy!("fcmpeq"),
            _ => &desc.6,
        };
        return (layout, desc.1, 0, desc.5);
    }
    (&desc.6, desc.1, 0, desc.5)
}
fn rendered_value(op: &str, pc: u64, r: Raw) -> Raw {
    let Raw::Imm(v) = r else { return r };
    let n = v as i32 as i64;
    let bits = match op {
        "BA" | "BCOND" | "BCONDA" | "FBCOND" | "FBCONDA" => 22,
        "CALL" => return Raw::Imm(pc.wrapping_add_signed(n) as i64),
        _ if op.starts_with("BPICC") || op.starts_with("BPXCC") || op.starts_with("BPFCC") => 19,
        _ if op.starts_with("BP") => 16,
        _ => return Raw::Imm(n),
    };
    Raw::Imm(pc.wrapping_add_signed(sign(n as u32, bits) * 4) as i64)
}
fn memory(base: Raw, off: Raw, arith: bool) -> Option<Operand> {
    let Raw::Reg(r) = base else { return None };
    let base = Register(classes::PUBLIC_REG[r as usize]);
    let (index, displacement) = match off {
        Raw::Reg(r) if r != classes::REG_G0 || arith => {
            (Some(Register(classes::PUBLIC_REG[r as usize])), 0)
        }
        Raw::Imm(n) => (None, n as i32),
        _ => (None, 0),
    };
    Some(Operand::Memory {
        base,
        index,
        displacement,
    })
}
fn print_part(r: Raw) -> AssemblyPart {
    match r {
        Raw::Reg(v) => AssemblyPart::Register {
            prefix: '%',
            name: classes::RAW_NAMES[v as usize],
        },
        Raw::Imm(v) => AssemblyPart::Integer(v),
    }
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
    fn value(&self, i: u8) -> Option<Raw> {
        self.raw
            .get(i as usize)
            .map(|r| rendered_value(self.desc.0, self.address, *r))
    }
    fn detail(&self) -> Option<Vec<Operand>> {
        let mut out = Vec::new();
        for p in self.layout.1 {
            out.push(match *p {
                Piece::Text(_) => continue,
                Piece::Fixed(n) => Operand::Register(Register(n)),
                Piece::Operand(i) => match self.value(i)? {
                    Raw::Imm(v) => Operand::Immediate(v),
                    Raw::Reg(r) => Operand::Register(Register(classes::PUBLIC_REG[r as usize])),
                },
                Piece::Memory(i) | Piece::Arith(i) => memory(
                    self.value(i)?,
                    self.value(i + 1)?,
                    matches!(p, Piece::Arith(_)),
                )?,
            });
        }
        if self.id == InstructionId::CASX {
            if let Some(Operand::Register(base)) = out.first().copied() {
                out[0] = Operand::Memory {
                    base,
                    index: None,
                    displacement: 0,
                };
            }
        }
        Some(out)
    }
    /// Original 5.0.9 alias template used by the custom-allocator C adapter.
    #[doc(hidden)]
    pub fn capstone5_alias_template(&self) -> Option<&'static [u8]> {
        self.desc
            .7
            .iter()
            .find(|a| std::ptr::eq(&a.1, self.layout))
            .map(|a| a.5)
    }
    pub fn write_operands(&self, w: &mut impl Write) -> fmt::Result {
        self.visit_operands(|p| p.write(w))
    }
    pub fn visit_operands(&self, mut emit: impl FnMut(AssemblyPart) -> fmt::Result) -> fmt::Result {
        let alias = self.desc.7.iter().any(|a| std::ptr::eq(&a.1, self.layout));
        let v = |i| self.value(i).ok_or(fmt::Error);
        for p in self.layout.1 {
            match *p {
                Piece::Text(s) => emit(if alias {
                    AssemblyPart::AliasLiteral(s)
                } else {
                    AssemblyPart::Literal(s)
                })?,
                Piece::Fixed(_) => (),
                Piece::Operand(i) => emit(print_part(v(i)?))?,
                Piece::Memory(i) | Piece::Arith(i) => {
                    emit(print_part(v(i)?))?;
                    let off = v(i + 1)?;
                    if matches!(p, Piece::Arith(_)) {
                        emit(AssemblyPart::Literal(", "))?;
                    } else if matches!(off, Raw::Reg(classes::REG_G0) | Raw::Imm(0)) {
                        continue;
                    } else {
                        emit(AssemblyPart::Literal("+"))?;
                    }
                    emit(print_part(off))?;
                }
            }
        }
        Ok(())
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
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        4
    }
}
impl Backend for Sparc {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let word = u32::from_be_bytes(*bytes.first_chunk().ok_or(DecodeError::Truncated {
            address,
            needed: 4,
            available: bytes.len(),
        })?);
        let (uid, raw) = tablegen::traverse(
            include_bytes!("data/Sparc32.bin"),
            word,
            |_| true,
            |uid, n, _| Some((uid, extract(word, recipes::RECIPES[n])?)),
        )
        .ok_or(DecodeError::Invalid { address })?;
        let desc = &writer::OPS[uid as usize];
        let (layout, id, cc, hint) = chosen(desc, &raw, self.mode);
        let mut mnemonic = layout.0.into();
        let mut cc = ConditionCode(cc);
        if layout.2 >= 0 {
            let n = raw
                .get(layout.2 as usize)
                .and_then(|v| v.imm())
                .ok_or(DecodeError::Invalid { address })? as u16;
            let fp =
                desc.0.starts_with("FB") || desc.0.starts_with("BPFCC") || desc.0.contains("FCC");
            cc = ConditionCode(256 + n + if fp && n < 16 { 16 } else { 0 });
            mnemonic = Cow::Owned(
                layout
                    .0
                    .replace('#', cc.name().ok_or(DecodeError::Invalid { address })?),
            );
        }
        let mut i = Instruction {
            id: InstructionId(id),
            size: 4,
            address,
            cc,
            hint: Hint(if layout.3 != 0 { layout.3 } else { hint }),
            operands: Vec::new(),
            desc,
            raw,
            layout,
            mnemonic,
        };
        i.operands = i.detail().ok_or(DecodeError::Unsupported {
            address,
            opcode: desc.0,
        })?;
        Ok(i)
    }
}
