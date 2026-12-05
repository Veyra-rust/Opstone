//! Fragments of the selected MIPS or SPARC assembly layout.
use std::fmt::{self, Write};
/// Literal spelling, raw register name and numeric argument of the reference printer.
/// Generated alias templates retain their literal spans for custom formatters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssemblyPart {
    Literal(&'static str),
    AliasLiteral(&'static str),
    Register { prefix: char, name: &'static str },
    Integer(i64),
    UnsignedByte(u8),
}
impl AssemblyPart {
    pub fn write(self, out: &mut impl Write) -> fmt::Result {
        match self {
            Self::Literal(s) | Self::AliasLiteral(s) => out.write_str(s),
            Self::Register { prefix, name } => write!(out, "{prefix}{name}"),
            Self::Integer(n) => crate::tablegen::legacy::number(n, out),
            Self::UnsignedByte(n) => crate::tablegen::legacy::number(n.into(), out),
        }
    }
}
