//! Stable Motorola 68K and TriCore printf argument sequences.
use super::*;
use crate::bindings::{cs_m68k, cs_m68k_op};
use opstone::tricore::{Profile, TriCore, WriterPart};
use opstone::Backend;
use std::ffi::CString;

pub(super) fn tricore(s: &mut Stream, cfg: &crate::Config, bytes: &[u8], pc: u64) {
    let Ok(i) = TriCore(Profile::from_mode(cfg.mode)).decode_one(bytes, pc) else {
        return;
    };
    let long = cfg!(all(
        target_pointer_width = "64",
        not(target_family = "windows"),
        not(target_vendor = "apple")
    ));
    s.literal(i.mnemonic().as_bytes());
    let mut first = true;
    i.visit_writer(|part| {
        if first {
            s.literal(b"\t");
            first = false;
        }
        match part {
            WriterPart::Literal(t) => s.literal(t.as_bytes()),
            WriterPart::Signed32(n) => {
                let fmt = match (n < 0, n.unsigned_abs() > 9) {
                    (true, true) => c"#-0x%x",
                    (true, false) => c"#-%u",
                    (false, true) => c"#0x%x",
                    (false, false) => c"#%u",
                };
                emit!(s, fmt, n.unsigned_abs());
            }
            WriterPart::Signed64(n) => {
                // These encodings use only nonnegative fields in 5.0.9.
                let fmt = match (n > 9, long) {
                    (true, true) => c"#0x%lx",
                    (true, false) => c"#0x%llx",
                    (false, true) => c"#%lu",
                    (false, false) => c"#%llu",
                };
                emit!(s, fmt, n as u64);
            }
            WriterPart::Unsigned32 { value, hash } => {
                let fmt = match (hash, value > 9) {
                    (true, true) => c"#0x%x",
                    (true, false) => c"#%u",
                    (false, true) => c"0x%x",
                    (false, false) => c"%u",
                };
                emit!(s, fmt, value);
            }
        }
    });
}

fn reg(id: u32) -> &'static CStr {
    names(8)
        .and_then(|t| t.lookup('r', id))
        .unwrap_or(c"invalid")
}

// Discriminants in capstone/m68k.h (5.0.9).
mod mode {
    pub(super) const NONE: u32 = 0;
    pub(super) const DATA: u32 = 1;
    pub(super) const ADDR: u32 = 2;
    pub(super) const INDIRECT: u32 = 3;
    pub(super) const POST_INC: u32 = 4;
    pub(super) const PRE_DEC: u32 = 5;
    pub(super) const DISP: u32 = 6;
    pub(super) const INDEX8: u32 = 7;
    pub(super) const BASE_DISP: u32 = 8;
    pub(super) const POST_INDEX: u32 = 9;
    pub(super) const PRE_INDEX: u32 = 10;
    pub(super) const PC_DISP: u32 = 11;
    pub(super) const PC_INDEX8: u32 = 12;
    pub(super) const PC_BASE_DISP: u32 = 13;
    pub(super) const PC_POST_INDEX: u32 = 14;
    pub(super) const PC_PRE_INDEX: u32 = 15;
    pub(super) const ABS_SHORT: u32 = 16;
    pub(super) const ABS_LONG: u32 = 17;
    pub(super) const IMMEDIATE: u32 = 18;
    pub(super) const BRANCH: u32 = 19;
}
const CAS2: u32 = 44;
const D0: u32 = 1;
const A0: u32 = 9;
fn address_operand(s: &mut Stream, d: &cs_m68k, op: &cs_m68k_op, pc: u32) {
    let v = unsafe { op.__bindgen_anon_1.imm };
    let m = &op.mem;
    let sign = if m.disp < 0 { c"-" } else { c"" };
    let spacing = c" ".as_ptr();
    let size = i32::from(if m.index_size != 0 { b'l' } else { b'w' });
    let base = reg(m.base_reg).as_ptr();
    let idx = reg(m.index_reg).as_ptr();
    let addr = (v as u32).wrapping_sub(A0) as i32;
    let base_id = (m.base_reg as i32) - A0 as i32;
    let disp = u32::from(m.disp.unsigned_abs());
    let mode = op.address_mode;
    use mode::*;
    match mode {
        NONE => match op.type_ {
            1 => {
                let name = reg(v as u32);
                emit!(s, c"%s", name.as_ptr());
            }
            6 => {
                let mut text = String::new();
                let _ = opstone::m68k::write_register_mask(&mut text, op.register_bits);
                let t = CString::new(text).unwrap();
                emit!(s, c"%s", t.as_ptr());
            }
            7 => {
                let first = reg(v as u32);
                let second = reg((v >> 32) as u32);
                emit!(s, c"%s:%s", first.as_ptr(), second.as_ptr());
            }
            _ => {}
        },
        DATA => emit!(s, c"d%d", (v as u32).wrapping_sub(D0) as i32),
        ADDR => emit!(s, c"a%d", addr),
        INDIRECT => emit!(s, c"(a%d)", addr),
        POST_INC => emit!(s, c"(a%d)+", addr),
        PRE_DEC => emit!(s, c"-(a%d)", addr),
        DISP => emit!(s, c"%s$%x(a%d)", sign.as_ptr(), disp, base_id),
        INDEX8 => emit!(
            s,
            c"%s$%x(%s,%s%s.%c)",
            sign.as_ptr(),
            disp,
            base,
            spacing,
            idx,
            size
        ),
        PC_DISP => emit!(s, c"$%x(pc)", pc.wrapping_add_signed(m.disp.into())),
        PC_INDEX8 => emit!(
            s,
            c"$%x(pc,%s%s.%c)",
            pc.wrapping_add_signed(m.disp.into()),
            spacing,
            idx,
            size
        ),
        ABS_SHORT => emit!(s, c"$%x.w", v),
        ABS_LONG => emit!(s, c"$%x.l", v),
        IMMEDIATE => {
            if d.op_size.type_ == 2 {
                match unsafe { d.op_size.__bindgen_anon_1.fpu_size } {
                    4 => emit!(s, c"#%f", f64::from(f32::from_bits(v as u32))),
                    8 => emit!(s, c"#%f", f64::from_bits(v)),
                    _ => emit!(s, c"#<unsupported>"),
                }
            } else {
                emit!(s, c"#$%x", v);
            }
        }
        BASE_DISP | PC_BASE_DISP => {
            if mode == PC_BASE_DISP {
                emit!(s, c"$%x", pc.wrapping_add(m.in_disp));
            } else if m.in_disp > 0 {
                emit!(s, c"$%x", m.in_disp);
            }
            s.literal(b"(");
            if mode == PC_BASE_DISP {
                emit!(s, c"pc,%s.%c", idx, size);
            } else {
                if m.base_reg != 0 {
                    emit!(s, c"a%d,%s", base_id, spacing);
                }
                emit!(s, c"%s.%c", idx, size);
            }
            if m.scale != 0 {
                emit!(s, c"%s*%s%d)", spacing, spacing, i32::from(m.scale));
            } else {
                s.literal(b")");
            }
        }
        POST_INDEX | PRE_INDEX | PC_POST_INDEX | PC_PRE_INDEX => {
            s.literal(b"([");
            if matches!(mode, PC_POST_INDEX | PC_PRE_INDEX) {
                emit!(s, c"$%x", pc.wrapping_add(m.in_disp));
            } else if m.in_disp > 0 {
                emit!(s, c"$%x", m.in_disp);
            }
            if m.base_reg != 0 {
                if m.in_disp > 0 {
                    emit!(s, c",%s%s", spacing, base);
                } else {
                    emit!(s, c"%s", base);
                }
            }
            let post = matches!(mode, POST_INDEX | PC_POST_INDEX);
            if post {
                s.literal(b"]");
            }
            if m.index_reg != 0 {
                emit!(s, c",%s%s.%c", spacing, idx, size);
            }
            if m.scale != 0 {
                emit!(s, c"%s*%s%d", spacing, spacing, i32::from(m.scale));
            }
            if !post {
                s.literal(b"]");
            }
            if m.out_disp > 0 {
                emit!(s, c",%s$%x", spacing, m.out_disp);
            }
            s.literal(b")");
        }
        BRANCH => emit!(s, c"$%x", pc.wrapping_add_signed(op.br_disp.disp)),
        _ => {}
    }
    if m.bitfield != 0 {
        emit!(s, c"{%d:%d}", i32::from(m.offset), i32::from(m.width));
    }
}

pub(super) fn m68k(s: &mut Stream, r: &Record, pc: u64) {
    let d = unsafe { &r.detail.__bindgen_anon_1.m68k };
    let ops = &d.operands[..usize::from(d.op_count)];
    if r.id == 0 {
        if let Some(op) = ops.first() {
            let v = unsafe { op.__bindgen_anon_1.imm };
            emit!(s, c"dc.w $%x", v);
        } else {
            emit!(s, c"dc.w $<unknown>");
        }
        return;
    }
    s.literal(r.mnemonic.as_bytes());
    s.literal(b" ");
    let pc = (pc as u32).wrapping_add(2);
    for (idx, op) in ops.iter().enumerate() {
        if idx > 0 {
            if r.id == CAS2 {
                s.literal(b",");
            } else {
                emit!(s, c",%s", c" ".as_ptr());
            }
        }
        if r.id == CAS2 && idx == 2 {
            let first = reg(D0 + (op.register_bits >> 4));
            let second = reg(D0 + (op.register_bits & 15));
            emit!(s, c"(%s):(%s)", first.as_ptr(), second.as_ptr());
        } else {
            address_operand(s, d, op, pc);
        }
    }
}
