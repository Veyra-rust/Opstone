//! Resolve TableGen operand recipes into typed display pieces without rendering text.
//! Derived from Capstone's AArch64InstPrinter.c and AArch64AddressingModes.h.
use super::decode::{Raw, RawOperand};
use std::fmt;
#[rustfmt::skip]
mod generated;
use generated::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ImmStyle {
    Signed,
    Signed32,
    Unsigned,
    Decimal,
    Bare,
    Mask,
    SystemReg,
    Coprocessor,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Piece {
    Literal(&'static str),
    Reg {
        index: usize,
        id: u16,
        spelling: &'static str,
    },
    Imm {
        index: usize,
        value: i64,
        style: ImmStyle,
    },
    Fp {
        index: usize,
        value: f64,
        short: bool,
    },
    Named {
        index: usize,
        value: i64,
        name: &'static str,
    },
    Modifier {
        index: usize,
        name: &'static str,
        amount: Option<u32>,
    },
    Lane {
        index: usize,
        value: i64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layout {
    pub mnemonic: &'static str,
    pub alias: bool,
    pub pieces: Vec<Piece>,
}

fn number(out: &mut impl fmt::Write, val: u64) -> fmt::Result {
    if val > 9 {
        write!(out, "0x{val:x}")
    } else {
        write!(out, "{val}")
    }
}

impl Layout {
    pub(super) fn unsigned_immediates(&mut self) {
        for piece in &mut self.pieces {
            if let Piece::Imm { value, style, .. } = piece {
                match style {
                    ImmStyle::Signed32 => {
                        *value = i64::from(*value as u32);
                        *style = ImmStyle::Unsigned;
                    }
                    ImmStyle::Signed => *style = ImmStyle::Unsigned,
                    _ => {}
                }
            }
        }
    }

    pub fn fmt_operands(&self, out: &mut impl fmt::Write) -> fmt::Result {
        for piece in &self.pieces {
            match *piece {
                Piece::Literal(s)
                | Piece::Named { name: s, .. }
                | Piece::Reg { spelling: s, .. } => out.write_str(s)?,
                Piece::Modifier { name, amount, .. } => {
                    out.write_str(name)?;
                    if let Some(n) = amount {
                        write!(out, " #{n}")?;
                    }
                }
                Piece::Lane { value, .. } => {
                    out.write_char('[')?;
                    number(out, value as u64)?;
                    out.write_char(']')?;
                }
                Piece::Fp { value, short, .. } => {
                    if short {
                        write!(out, "#{value:.1}")?
                    } else {
                        write!(out, "#{value:.8}")?
                    }
                }
                Piece::Imm { value, style, .. } => match style {
                    ImmStyle::Decimal => write!(out, "#{value}")?,
                    ImmStyle::Signed | ImmStyle::Signed32 => {
                        out.write_str(if value < 0 { "#-" } else { "#" })?;
                        number(out, value.unsigned_abs())?;
                    }
                    ImmStyle::Unsigned => {
                        out.write_char('#')?;
                        number(out, value as u64)?;
                    }
                    ImmStyle::Bare => number(out, value as u64)?,
                    ImmStyle::Mask => {
                        if value == 0 {
                            out.write_str("#0000000000000000")?;
                        } else {
                            write!(out, "#{:#016x}", value as u64)?;
                        }
                    }
                    ImmStyle::SystemReg => write!(
                        out,
                        "s{}_{}_c{}_c{}_{}",
                        (value >> 14) & 3,
                        (value >> 11) & 7,
                        (value >> 7) & 15,
                        (value >> 3) & 15,
                        value & 7
                    )?,
                    ImmStyle::Coprocessor => {
                        out.write_char('c')?;
                        number(out, value as u64)?;
                    }
                },
            }
        }
        Ok(())
    }
}
impl fmt::Display for Layout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic)?;
        if !self.pieces.is_empty() {
            f.write_str(" ")?;
            self.fmt_operands(f)?;
        }
        Ok(())
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub(super) enum Method {
    Operand,
    VRegOperand,
    SVERegOp(u8),
    Matrix(u8),
    PredicateAsCounter(u8),
    MatrixTile,
    MatrixTileVector(u8),
    MatrixTileList,
    MatrixIndex(u8),
    TypedVectorList(u8, u8),
    GPRSeqPairsClassOperand(u8),
    SyspXzrPair,
    GPR64as32,
    GPR64x8,
    ZPRasFPR(u8),
    Imm,
    ImmHex,
    SImm(u8),
    ImmScale(u8),
    UImm12Offset(u8),
    ImmRangeScale(u8, u8),
    PostIncOperand(u8),
    Shifter,
    ShiftedRegister,
    AddSubImm,
    ExtendedRegister,
    ArithExtend,
    MemExtend(u8, u8),
    RegWithShiftExtend(u8, u8, u8, u8),
    Imm8OptLsl(u8, u8),
    LogicalImm(u8, u8),
    SVELogicalImm(u8, u8),
    SIMDType10Operand,
    VectorIndex(u8),
    AlignedLabel,
    AdrAdrpLabel,
    ComplexRotationOp(u8, u8),
    FPImmOperand,
    ExactFPImm(u8, u8),
    CondCode,
    InverseCondCode,
    SVEPattern,
    SVEVecLenSpecifier,
    SVCROp,
    BTIHintOp,
    PSBHintOp,
    BarrierOption,
    BarriernXSOption,
    AppleSysBarrierOption,
    MRSSystemRegister,
    MSRSystemRegister,
    SystemPStateField,
    SysCROperand,
    PrefetchOp(u8),
    RPRFMOperand,
}

pub(crate) fn register_name(id: u16) -> Option<&'static str> {
    REGS.get(id as usize).copied()
}
fn immediate(raw: &Raw, i: usize) -> Option<i64> {
    if let RawOperand::Imm(n) = raw.operands.get(i)? {
        Some(*n)
    } else {
        None
    }
}
fn register(raw: &Raw, i: usize) -> Option<u16> {
    if let RawOperand::Reg(r) = raw.operands.get(i)? {
        Some(*r)
    } else {
        None
    }
}

fn mask(bits: u8) -> u64 {
    u64::MAX >> (64 - bits)
}
pub(crate) fn logical(value: i64, width: u8) -> Option<u64> {
    let n_imms = ((value >> 6) & 64) | (!value & 63);
    if n_imms < 2 {
        return None;
    }
    let mut size = 1u8 << (n_imms as u64).ilog2();
    let ones = (value as u8 & (size - 1)) + 1;
    if ones == size || size > width {
        return None;
    }
    let rotation = ((value >> 6) as u8) & (size - 1);
    let ones = mask(ones);
    let mut result =
        ((ones >> rotation) | ones.wrapping_shl((size - rotation) as u32)) & mask(size);
    while size < width {
        result |= result << size;
        size *= 2;
    }
    Some(result)
}
fn sign_extend(v: u64, width: u8) -> i64 {
    ((v << (64 - width)) as i64) >> (64 - width)
}

fn custom_predicate(test: i16, value: i64) -> bool {
    match test {
        4 => value != 14 && value != 15,
        8 => lookup(BTI_NAMES, value ^ 32).is_some(),
        9 => lookup(PSB_NAMES, value).is_some(),
        1..=3 | 5..=7 => {
            let Some(v) = logical(value, 64) else {
                return false;
            };
            let bits = match test {
                1 => 8,
                2 | 5 => 16,
                3 | 6 => 32,
                _ => 64,
            };
            if v.rotate_left(bits) != v {
                return false;
            }
            if test <= 3 {
                return true;
            }
            for size in [8, 16, 32, 64] {
                if v.rotate_left(size) == v {
                    let x = sign_extend(v, size as u8);
                    if size == 8
                        || (-128..=127).contains(&x)
                        || ((x & 255) == 0 && (-32768..=32767).contains(&x))
                        || (size == 16 && (x & 255) == 0)
                    {
                        return false;
                    }
                }
            }
            true
        }
        _ => false,
    }
}
fn alias_recipe(raw: &Raw) -> Option<(u16, u16)> {
    let row = ALIAS_OPS
        .binary_search_by_key(&raw.opcode, |row| row.0)
        .ok()?;
    let (_, start, n) = ALIAS_OPS[row];
    for &(mnemonic, program, begin, count, arity) in &PATTERNS[start as usize..(start + n) as usize]
    {
        if raw.operands.len() != arity as usize {
            return None;
        }
        let matched = CHECKS[begin as usize..begin as usize + count as usize]
            .iter()
            .enumerate()
            .all(|(i, &(kind, v))| match kind {
                0 => true,
                1 => immediate(raw, i) == Some(v as i64),
                2 => register(raw, i) == Some(v as u16),
                3 => register(raw, i).is_some_and(|r| register(raw, v as usize) == Some(r)),
                4 => register(raw, i).is_some_and(|r| {
                    CLASSES[v as usize]
                        .get(r as usize / 8)
                        .is_some_and(|b| b & (1 << (r % 8)) != 0)
                }),
                5 => immediate(raw, i).is_some_and(|x| custom_predicate(v, x)),
                _ => false,
            });
        if matched {
            return Some((mnemonic, program));
        }
    }
    None
}
fn lookup(table: &[(i64, &'static str)], value: i64) -> Option<&'static str> {
    table.iter().find(|(v, _)| *v == value).map(|(_, s)| *s)
}
const CC: [&str; 16] = [
    "eq", "ne", "hs", "lo", "mi", "pl", "vs", "vc", "hi", "ls", "ge", "lt", "gt", "le", "al", "nv",
];
const BCC: [&str; 16] = [
    "b.eq", "b.ne", "b.hs", "b.lo", "b.mi", "b.pl", "b.vs", "b.vc", "b.hi", "b.ls", "b.ge", "b.lt",
    "b.gt", "b.le", "b.al", "b.nv",
];
const BCCC: [&str; 16] = [
    "bc.eq", "bc.ne", "bc.hs", "bc.lo", "bc.mi", "bc.pl", "bc.vs", "bc.vc", "bc.hi", "bc.ls",
    "bc.ge", "bc.lt", "bc.gt", "bc.le", "bc.al", "bc.nv",
];

pub(super) fn methods(raw: &Raw, aliases: bool) -> impl Iterator<Item = (Method, usize)> + '_ {
    let recipe = if aliases { alias_recipe(raw) } else { None };
    let program = recipe
        .or_else(|| REAL.get(raw.opcode as usize).copied())
        .map(|row| row.1)
        .unwrap_or(0);
    PROGRAMS[program as usize]
        .iter()
        .filter(|(kind, _)| *kind != 0)
        .map(|&(kind, i)| (METHODS[kind as usize - 1], i as usize))
}

pub(crate) fn lower(raw: &Raw, address: u64, aliases: bool, offset_only: bool) -> Option<Layout> {
    let alias = if aliases { alias_recipe(raw) } else { None };
    let (m, p) = alias.unwrap_or(*REAL.get(raw.opcode as usize)?);
    let mut mnemonic = MNEMONICS[m as usize];
    if mnemonic.is_empty() {
        return None;
    }
    if mnemonic == "b." || mnemonic == "bc." {
        mnemonic =
            *(if mnemonic == "b." { &BCC } else { &BCCC }).get(immediate(raw, 0)? as usize)?;
    }
    let seq = PROGRAMS[p as usize];
    let mut ctx = Context {
        raw,
        address,
        offset_only,
        pieces: Vec::with_capacity(seq.len()),
    };
    for &(method, arg) in seq {
        if method == 0 {
            ctx.literal(LITERALS[arg as usize]);
        } else {
            ctx.emit(METHODS[method as usize - 1], arg as usize)?;
        }
    }
    Some(Layout {
        mnemonic,
        alias: alias.is_some(),
        pieces: ctx.pieces,
    })
}
struct Context<'a> {
    raw: &'a Raw,
    address: u64,
    offset_only: bool,
    pieces: Vec<Piece>,
}
impl Context<'_> {
    fn literal(&mut self, s: &'static str) {
        if !s.is_empty() {
            self.pieces.push(Piece::Literal(s));
        }
    }
    fn reg(&mut self, index: usize, id: u16, vreg: bool) -> Option<()> {
        let spelling = if vreg {
            *VREGS.get(id as usize)?
        } else {
            register_name(id)?
        };
        self.pieces.push(Piece::Reg {
            index,
            id,
            spelling,
        });
        Some(())
    }
    fn imm(&mut self, index: usize, value: i64, style: ImmStyle) {
        self.pieces.push(Piece::Imm {
            index,
            value,
            style,
        });
    }
    fn named(&mut self, index: usize, value: i64, name: Option<&'static str>) {
        if let Some(name) = name {
            self.pieces.push(Piece::Named { index, value, name });
        } else {
            self.imm(index, value, ImmStyle::Unsigned);
        }
    }
    fn modifier(&mut self, index: usize, name: &'static str, amount: Option<u32>) {
        self.pieces.push(Piece::Modifier {
            index,
            name,
            amount,
        });
    }
    fn shift(&mut self, index: usize) -> Option<()> {
        let v = immediate(self.raw, index)?;
        if v != 0 {
            let name = *["lsl", "lsr", "asr", "ror", "msl"].get((v >> 6) as usize)?;
            self.literal(", ");
            self.modifier(index, name, Some((v & 63) as u32));
        }
        Some(())
    }
    fn mem_extend(&mut self, index: usize, signed: bool, shift: bool, kind: u8, bits: u8) {
        let name = match (signed, kind) {
            (true, b'x') => "sxtx",
            (true, _) => "sxtw",
            (false, b'x') => "lsl",
            _ => "uxtw",
        };
        let amount = if shift {
            Some((bits / 8).ilog2())
        } else if name == "lsl" {
            Some(0)
        } else {
            None
        };
        self.modifier(index, name, amount);
    }
    fn emit(&mut self, method: Method, i: usize) -> Option<()> {
        use ImmStyle::*;
        use Method::*;
        let raw = self.raw;
        let r = || register(raw, i);
        let v = || immediate(raw, i);
        match method {
            Operand => {
                if let Some(r) = r() {
                    self.reg(i, r, false)?;
                } else {
                    self.imm(i, v()?, Signed);
                }
            }
            VRegOperand => self.reg(i, r()?, true)?,
            SVERegOp(s) => {
                self.reg(i, r()?, false)?;
                self.literal(suffix(0, s)?);
            }
            Matrix(bits) | PredicateAsCounter(bits) => {
                self.reg(i, r()?, false)?;
                self.literal(width_suffix(bits)?);
            }
            MatrixTile => self.reg(i, r()?, false)?,
            MatrixTileVector(vertical) => {
                let id = r()?;
                let table = if vertical != 0 { VERTICAL } else { HORIZONTAL };
                self.pieces.push(Piece::Reg {
                    index: i,
                    id,
                    spelling: table.get(id as usize)?,
                });
            }
            MatrixTileList => {
                let bits = v()?;
                self.literal("{");
                let mut first = true;
                for bit in 0..8 {
                    if bits & (1 << bit) != 0 {
                        if !first {
                            self.literal(", ");
                        }
                        self.reg(i, ZAD0 + bit, false)?;
                        first = false;
                    }
                }
                self.literal("}");
            }
            MatrixIndex(scale) => self.imm(i, v()? * i64::from(scale), Bare),
            TypedVectorList(lanes, kind) => {
                let members = *MEMBERS.get(r()? as usize)?;
                let suffix = suffix(lanes, kind)?;
                self.literal("{ ");
                let range = members.len() > 2
                    && members
                        .windows(2)
                        .all(|a| a[0].checked_add(1) == Some(a[1]))
                    && register_name(members[0])?.starts_with(['z', 'p']);
                for (n, &id) in members.iter().enumerate() {
                    if range && n != 0 && n + 1 != members.len() {
                        continue;
                    }
                    if n != 0 {
                        self.literal(if range { " - " } else { ", " });
                    }
                    let id = if (D0..D0 + 32).contains(&id) {
                        id - D0 + Q0
                    } else {
                        id
                    };
                    self.reg(i, id, (Q0..Q0 + 32).contains(&id))?;
                    self.literal(suffix);
                }
                self.literal(" }");
            }
            GPRSeqPairsClassOperand(_) => {
                let members = MEMBERS.get(r()? as usize)?;
                self.reg(i, *members.first()?, false)?;
                self.literal(", ");
                self.reg(i, *members.get(1)?, false)?;
            }
            GPR64x8 => self.reg(i, *MEMBERS.get(r()? as usize)?.first()?, false)?,
            GPR64as32 => {
                let id = match r()? {
                    FP => W0 + 29,
                    LR => W0 + 30,
                    SP => WSP,
                    XZR => WZR,
                    id => id.checked_sub(X0)? + W0,
                };
                self.reg(i, id, false)?;
            }
            SyspXzrPair => {
                self.reg(i, r()?, false)?;
                self.literal(", ");
                self.reg(i, r()?, false)?;
            }
            ZPRasFPR(bits) => {
                let base = match bits {
                    8 => B0,
                    16 => H0,
                    32 => S0,
                    64 => D0,
                    128 => Q0,
                    _ => return None,
                };
                self.reg(i, r()?.checked_sub(Z0)? + base, false)?;
            }
            Imm | ImmHex => self.imm(i, v()?, Signed),
            SImm(_) => self.imm(i, v()?, Signed32),
            ImmScale(s) => self.imm(i, v()? * i64::from(s), Signed32),
            UImm12Offset(s) => self.imm(i, v()? * i64::from(s), Unsigned),
            ImmRangeScale(s, end) => {
                let first = v()? * i64::from(s);
                self.imm(i, first, Bare);
                self.literal(":");
                self.imm(i, first + i64::from(end), Bare);
            }
            PostIncOperand(step) => {
                if r()? == XZR {
                    self.imm(i, i64::from(step), Unsigned);
                } else {
                    self.reg(i, r()?, false)?;
                }
            }
            Shifter => self.shift(i)?,
            ShiftedRegister => {
                self.reg(i, r()?, false)?;
                self.shift(i + 1)?;
            }
            AddSubImm => {
                self.imm(i, v()? & 0xfff, Unsigned);
                self.shift(i + 1)?;
            }
            ExtendedRegister => {
                self.reg(i, r()?, false)?;
                self.emit(ArithExtend, i + 1)?;
            }
            ArithExtend => {
                let val = v()? as usize;
                let ext = (val >> 3) & 7;
                let amount = (val & 7) as u32;
                let stack_alias = [0, 1]
                    .iter()
                    .filter_map(|&idx| register(raw, idx))
                    .any(|id| (ext == 2 && id == WSP) || (ext == 3 && id == SP));
                if !stack_alias || amount != 0 {
                    self.literal(", ");
                    self.modifier(
                        i,
                        if stack_alias {
                            "lsl"
                        } else {
                            [
                                "uxtb", "uxth", "uxtw", "uxtx", "sxtb", "sxth", "sxtw", "sxtx",
                            ][ext]
                        },
                        (amount != 0).then_some(amount),
                    );
                }
            }
            MemExtend(kind, bits) => {
                self.mem_extend(i, v()? != 0, immediate(raw, i + 1)? != 0, kind, bits)
            }
            RegWithShiftExtend(sign, bits, kind, s) => {
                self.reg(i, r()?, false)?;
                self.literal(suffix(0, s)?);
                if sign != 0 || bits != 8 || kind == b'w' {
                    self.literal(", ");
                    self.mem_extend(i, sign != 0, bits != 8, kind, bits);
                }
            }
            Imm8OptLsl(width, unsigned) => {
                let val = v()? as u8;
                let shift = immediate(raw, i + 1)? & 63;
                let scaled = if unsigned != 0 {
                    i64::from(val)
                } else {
                    i64::from(val as i8)
                }
                .wrapping_shl(shift as u32);
                self.imm(
                    i,
                    if unsigned != 0 {
                        (scaled as u64 & mask(width)) as i64
                    } else {
                        sign_extend(scaled as u64, width)
                    },
                    if unsigned != 0 {
                        Unsigned
                    } else if width <= 32 {
                        Signed32
                    } else {
                        Signed
                    },
                );
                if val == 0 && shift != 0 {
                    self.shift(i + 1)?;
                }
            }
            LogicalImm(width, _) => self.imm(i, logical(v()?, width)? as i64, Unsigned),
            SVELogicalImm(width, _) => {
                let bits = logical(v()?, 64)? & mask(width);
                let val = sign_extend(bits, width);
                if val == i64::from(val as i16) || bits <= 65535 {
                    self.imm(i, val, if width <= 32 { Signed32 } else { Signed });
                } else {
                    self.imm(i, bits as i64, Unsigned);
                }
            }
            SIMDType10Operand => {
                let imm = v()?;
                let bits = (0..8)
                    .filter(|bit| imm & (1 << bit) != 0)
                    .fold(0u64, |out, bit| out | (255u64 << (bit * 8)));
                self.imm(i, bits as i64, Mask);
            }
            VectorIndex(scale) => self.pieces.push(Piece::Lane {
                index: i,
                value: v()? * i64::from(scale),
            }),
            AlignedLabel
                if raw.operands.is_empty()
                    && matches!(
                        raw.opcode,
                        AUTIASPPCI | AUTIBSPPCI | RETAASPPCI | RETABSPPCI
                    ) =>
            {
                // These upstream hooks leave the MC operand slot zero-initialized.
                self.imm(i, 0, Unsigned);
            }
            AlignedLabel | AdrAdrpLabel => {
                let (base, scale) = match method {
                    AlignedLabel => (self.address, 4),
                    _ if raw.opcode == ADRP => (self.address & !4095, 4096),
                    _ => (self.address, 1),
                };
                let delta = v()?.wrapping_mul(scale);
                if self.offset_only {
                    self.imm(i, delta, Unsigned);
                } else {
                    self.imm(i, base.wrapping_add_signed(delta) as i64, Bare);
                }
            }
            ComplexRotationOp(angle, rem) => {
                self.imm(i, v()? * i64::from(angle) + i64::from(rem), Decimal)
            }
            FPImmOperand => {
                let n = v()? as u32;
                let exp = (n >> 4) & 7;
                let bits = ((n >> 7) & 1) << 31
                    | (if exp & 4 == 0 { 1 << 30 } else { 31 << 25 })
                    | ((exp & 3) << 23)
                    | ((n & 15) << 19);
                self.pieces.push(Piece::Fp {
                    index: i,
                    value: f64::from(f32::from_bits(bits)),
                    short: false,
                });
            }
            ExactFPImm(zero, one) => self.pieces.push(Piece::Fp {
                index: i,
                value: f64::from(if v()? == 0 { zero } else { one }) / 2.0,
                short: true,
            }),
            CondCode | InverseCondCode => {
                let cc = if matches!(method, InverseCondCode) {
                    v()? ^ 1
                } else {
                    v()?
                };
                self.named(i, cc, CC.get(cc as usize).copied());
            }
            SysCROperand => self.imm(i, v()?, Coprocessor),
            MRSSystemRegister | MSRSystemRegister => {
                let value = v()?;
                let read = matches!(method, MRSSystemRegister);
                let start = SYSREGS.partition_point(|row| row.0 < value);
                let name = SYSREGS[start..]
                    .iter()
                    .take_while(|row| row.0 == value)
                    .find(|row| if read { row.2 } else { row.3 })
                    .map(|row| row.1);
                if name.is_some() {
                    self.named(i, value, name)
                } else {
                    self.imm(i, value, SystemReg);
                }
            }
            AppleSysBarrierOption => self.named(
                i,
                v()?,
                Some(
                    ["osh", "nsh", "ish", "sy"]
                        .get(v()? as usize)
                        .copied()
                        .unwrap_or("<undefined>"),
                ),
            ),
            SystemPStateField => self.named(
                i,
                v()?,
                lookup(PSTATEIMM0_15_NAMES, v()?).or_else(|| lookup(PSTATEIMM0_1_NAMES, v()?)),
            ),
            SVEPattern | SVEVecLenSpecifier | BTIHintOp | PSBHintOp | SVCROp | BarrierOption
            | BarriernXSOption | PrefetchOp(_) | RPRFMOperand => {
                let value = if matches!(method, BTIHintOp) {
                    v()? ^ 32
                } else if raw.opcode == TSB {
                    0
                } else {
                    v()?
                };
                let table = match method {
                    SVEPattern => SVEPREDPAT_NAMES,
                    SVEVecLenSpecifier => SVEVECLENSPECIFIER_NAMES,
                    BTIHintOp => BTI_NAMES,
                    PSBHintOp => PSB_NAMES,
                    SVCROp => SVCR_NAMES,
                    BarrierOption if raw.opcode == ISB => ISB_NAMES,
                    BarrierOption if raw.opcode == TSB => TSB_NAMES,
                    BarrierOption => DB_NAMES,
                    BarriernXSOption => DBNXS_NAMES,
                    PrefetchOp(0) => PRFM_NAMES,
                    PrefetchOp(_) => SVEPRFM_NAMES,
                    _ => RPRFM_NAMES,
                };
                self.named(i, value, lookup(table, value));
            }
        }
        Some(())
    }
}
fn width_suffix(bits: u8) -> Option<&'static str> {
    Some(match bits {
        0 => "",
        8 => ".b",
        16 => ".h",
        32 => ".s",
        64 => ".d",
        128 => ".q",
        _ => return None,
    })
}
fn suffix(lanes: u8, kind: u8) -> Option<&'static str> {
    Some(match (lanes, kind) {
        (_, 0) => "",
        (0, b'b') => ".b",
        (0, b'd') => ".d",
        (0, b'h') => ".h",
        (0, b'q') => ".q",
        (0, b's') => ".s",
        (16, b'b') => ".16b",
        (1, b'd') => ".1d",
        (2, b'd') => ".2d",
        (2, b's') => ".2s",
        (4, b'h') => ".4h",
        (4, b's') => ".4s",
        (8, b'b') => ".8b",
        (8, b'h') => ".8h",
        _ => return None,
    })
}
