use super::*;
use crate::bindings::m680x_op_idx;
use opstone::m680x::{Cpu, Register};
fn reg(s: &mut Stream, n: u32) {
    if let Some(name) = names(10).and_then(|t| t.lookup('r', n)) {
        s.literal(name.to_bytes());
    }
}
fn index(s: &mut Stream, idx: m680x_op_idx, cpu12: bool) {
    let pc = idx.base_reg == u32::from(Register::PC.0) && idx.offset_bits != 0;
    if idx.flags & 1 != 0 {
        s.literal(b"[");
    }
    if idx.offset_reg != 0 {
        reg(s, idx.offset_reg);
    } else if pc {
        emit!(s, c"$%04x", u32::from(idx.offset_addr));
    } else if idx.offset_bits != 0 {
        emit!(s, c"%d", i32::from(idx.offset));
    } else if idx.inc_dec != 0 && cpu12 {
        emit!(s, c"%d", i32::from(idx.inc_dec).abs());
    }
    if idx.flags & 2 == 0 {
        emit!(s, c", ");
    }
    let step: &[u8] = match (cpu12, idx.inc_dec) {
        (_, 0) => b"",
        (true, -128..=-1) => b"-",
        (true, _) => b"+",
        (false, -2) => b"--",
        (false, -1) => b"-",
        (false, 1) => b"+",
        (false, 2) => b"++",
        _ => b"",
    };
    if idx.flags & 4 == 0 {
        s.literal(step);
    }
    reg(s, idx.base_reg);
    if pc {
        emit!(s, c"r");
    }
    if idx.flags & 4 != 0 {
        s.literal(step);
    }
    if idx.flags & 1 != 0 {
        emit!(s, c"]");
    }
}
pub(super) fn render(s: &mut Stream, cfg: &crate::Config, r: &Record) {
    let d = unsafe { &r.detail.__bindgen_anon_1.m680x };
    let ops = &d.operands[..d.op_count as usize];
    if r.mnemonic == "fcb" {
        if let Some(op) = ops.first() {
            emit!(s, c"fcb $%02x", op.__bindgen_anon_1.imm);
        } else {
            s.literal(b"fcb $<unknown>");
        }
        return;
    }
    s.literal(r.mnemonic.as_bytes());
    s.literal(b" ");
    let sep: &[u8] = if r.mnemonic != "tfm" && ops.len() > 1 && ops.iter().any(|op| op.type_ == 3) {
        b"; "
    } else {
        b", "
    };
    let skip = (d.flags & 3).count_ones() as usize;
    for (n, op) in ops.iter().skip(skip).enumerate() {
        if n != 0 {
            s.literal(sep);
        }
        let v = &op.__bindgen_anon_1;
        match op.type_ {
            1 => reg(s, unsafe { v.reg }),
            2 if cfg.unsigned => {
                let n = unsafe { v.imm } as u32;
                emit!(
                    s,
                    c"#%u",
                    match op.size {
                        1 => n & 255,
                        2 => n & 65535,
                        _ => n,
                    }
                );
            }
            2 => emit!(s, c"#%d", v.imm),
            3 => index(
                s,
                unsafe { v.idx },
                Cpu::from_mode(cfg.mode) == Some(Cpu::Cpu12),
            ),
            4 => {
                let e = unsafe { v.ext };
                let fmt = if e.indirect {
                    c"[$%04x]"
                } else if e.address < 256 {
                    c">$%04x"
                } else {
                    c"$%04x"
                };
                emit!(s, fmt, u32::from(e.address));
            }
            5 => emit!(s, c"$%02x", u32::from(v.direct_addr)),
            6 => emit!(s, c"$%04x", u32::from(v.rel.address)),
            7 => emit!(s, c"%u", u32::from(v.const_val)),
            _ => s.literal(b"<invalid_operand>"),
        }
    }
}
