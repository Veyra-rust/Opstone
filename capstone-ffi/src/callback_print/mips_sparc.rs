use super::*;
use opstone::{
    assembly::AssemblyPart,
    mips::{self, AliasStyle, Mips},
    sparc::{self, Sparc},
    Backend, Endian,
};
use std::{ffi::CString, fmt};
fn part(s: &mut Stream, t: AssemblyPart) -> fmt::Result {
    match t {
        AssemblyPart::Literal(l) => s.literal(l.as_bytes()),
        AssemblyPart::AliasLiteral(l) => {
            for b in l.bytes() {
                emit!(s, c"%c", i32::from(b));
            }
        }
        AssemblyPart::Register { prefix: '$', name } => {
            let name = CString::new(name).map_err(|_| fmt::Error)?;
            emit!(s, c"$%s", name.as_ptr());
        }
        AssemblyPart::Register { name, .. } => {
            s.literal(b"%");
            s.literal(name.as_bytes());
        }
        AssemblyPart::UnsignedByte(n) => {
            let fmt = if n > 9 { c"0x%x" } else { c"%u" };
            emit!(s, fmt, u32::from(n));
        }
        AssemblyPart::Integer(n) => numeric::int64(s, n),
    }
    Ok(())
}
pub(super) fn render(s: &mut Stream, cfg: &crate::Config, bytes: &[u8], pc: u64) {
    if cfg.arch == 2 {
        let Some(mode) = mips::Mode::from_bits(cfg.mode & 0x7fff_ffff) else {
            return;
        };
        let endian = if cfg.mode >> 31 != 0 {
            Endian::Big
        } else {
            Endian::Little
        };
        if let Ok(i) = Mips::new(mode, endian).decode_one(bytes, pc) {
            if i.alias_style == AliasStyle::Manual {
                let name = CString::new(i.mnemonic()).expect("generated mnemonic");
                emit!(s, c"%s\t", name.as_ptr());
            } else {
                s.literal(i.mnemonic().as_bytes());
                s.literal(b"\t");
            }
            let _ = i.visit_operands(|t| part(s, t));
        }
    } else {
        let mode = if cfg.mode & 16 != 0 {
            sparc::Mode::V9
        } else {
            sparc::Mode::V8
        };
        if let Ok(i) = Sparc::new(mode).decode_one(bytes, pc) {
            s.literal(i.mnemonic().as_bytes());
            s.literal(b"\t");
            let _ = i.visit_operands(|t| part(s, t));
        }
    }
}
