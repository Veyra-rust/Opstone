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
fn alias(s: &Stream, raw: &[u8]) -> Option<crate::allocation::Block> {
    let end = raw
        .iter()
        .position(|c| matches!(c, b' ' | b'\t'))
        .unwrap_or(raw.len());
    s.heap.printer_string(raw, raw.len() + 1, end)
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
            let mut manual_name = None;
            let template = i.capstone5_alias_template();
            let _generated = template
                .filter(|_| i.alias_style == AliasStyle::Generated)
                .and_then(|raw| alias(s, raw));
            if i.alias_style == AliasStyle::Manual {
                let name = CString::new(i.mnemonic()).expect("generated mnemonic");
                emit!(s, c"%s\t", name.as_ptr());
            } else {
                s.literal(i.mnemonic().as_bytes());
                s.literal(b"\t");
            }
            let _ = i.visit_operands(|t| {
                part(s, t)?;
                if i.alias_style == AliasStyle::Manual && manual_name.is_none() {
                    manual_name = template.and_then(|raw| alias(s, raw));
                }
                Ok(())
            });
        }
    } else {
        let mode = if cfg.mode & 16 != 0 {
            sparc::Mode::V9
        } else {
            sparc::Mode::V8
        };
        if let Ok(i) = Sparc::new(mode).decode_one(bytes, pc) {
            let _generated = i.capstone5_alias_template().and_then(|raw| alias(s, raw));
            s.literal(i.mnemonic().as_bytes());
            s.literal(b"\t");
            let _ = i.visit_operands(|t| part(s, t));
        }
    }
}
