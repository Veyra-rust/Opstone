//! Raw operands and alias predicates used by the legacy TableGen backends.
use std::fmt::{self, Write};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Raw {
    Reg(u16),
    Imm(i64),
}
impl Raw {
    pub(crate) fn reg(self) -> Option<u16> {
        match self {
            Self::Reg(r) => Some(r),
            _ => None,
        }
    }
    pub(crate) fn imm(self) -> Option<i64> {
        match self {
            Self::Imm(n) => Some(n),
            _ => None,
        }
    }
}
pub(crate) fn number(n: i64, w: &mut impl Write) -> fmt::Result {
    if n.unsigned_abs() < 10 {
        write!(w, "{n}")
    } else {
        if n < 0 {
            w.write_char('-')?;
        }
        write!(w, "{:#x}", n.unsigned_abs())
    }
}
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Cond {
    Count(u8),
    IsReg(u8),
    IsImm(u8),
    Reg(u8, u16),
    Imm(u8, i64),
    SameReg(u8, u8),
    Class(u8, &'static [u16]),
}
impl Cond {
    pub(crate) fn matches(&self, r: &[Raw]) -> bool {
        let at = |i: u8| r.get(i as usize).copied();
        match *self {
            Self::SameReg(i, j) => at(i).and_then(Raw::reg).is_some() && at(i) == at(j),
            Self::Count(n) => r.len() == usize::from(n),
            Self::IsReg(i) => at(i).and_then(Raw::reg).is_some(),
            Self::IsImm(i) => at(i).and_then(Raw::imm).is_some(),
            Self::Reg(i, v) => at(i) == Some(Raw::Reg(v)),
            Self::Imm(i, v) => at(i) == Some(Raw::Imm(v)),
            Self::Class(i, c) => at(i).and_then(Raw::reg).is_some_and(|v| c.contains(&v)),
        }
    }
}
