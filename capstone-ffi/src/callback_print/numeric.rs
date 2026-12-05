use super::*;
use opstone::{
    riscv::{Mode, PrintedImmediate, RiscV},
    xcore::XCore,
    Backend,
};
use std::fmt;

impl fmt::Write for Stream {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.literal(s.as_bytes());
        Ok(())
    }
}

pub(super) fn int64(s: &mut Stream, n: i64) {
    let long = cfg!(all(
        target_pointer_width = "64",
        not(target_family = "windows"),
        not(target_vendor = "apple")
    ));
    let fmt = match (n, long) {
        (..=-10, true) => c"-0x%lx",
        (..=-10, false) => c"-0x%llx",
        (-9..=-1, true) => c"-%lu",
        (-9..=-1, false) => c"-%llu",
        (0..=9, true) => c"%lu",
        (0..=9, false) => c"%llu",
        _ => hex64(),
    };
    emit!(s, fmt, n.unsigned_abs());
}
fn int32(s: &mut Stream, n: i32) {
    let fmt = match n {
        ..=-10 => c"-0x%x",
        -9..=-1 => c"-%u",
        0..=9 => c"%u",
        _ => c"0x%x",
    };
    emit!(s, fmt, n.unsigned_abs());
}
pub(super) fn render(s: &mut Stream, cfg: &crate::Config, r: &Record, bytes: &[u8], pc: u64) {
    s.literal(r.mnemonic.as_bytes());
    if r.args.is_empty() {
        return;
    }
    s.literal(b"\t");
    if cfg.arch == 7 {
        if let Ok(insn) = XCore.decode_one(bytes, pc) {
            let _ = insn.write_operands_with(s, |out, n| {
                int32(out, n);
                Ok(())
            });
        }
    } else {
        let isa = if cfg.mode & 2 == 0 {
            Mode::Rv32
        } else {
            Mode::Rv64
        };
        if let Ok(insn) = RiscV::new(isa, cfg.mode & 4 != 0).decode_one(bytes, pc) {
            let _ = insn.write_operands_with(s, |out, n| {
                match n {
                    PrintedImmediate::Integer(n) => int64(out, n),
                    PrintedImmediate::Csr(n) => emit!(out, c"%u", u32::from(n)),
                }
                Ok(())
            });
        }
    }
}
