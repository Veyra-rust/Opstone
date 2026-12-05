use super::*;
use crate::bindings::{cs_sh, sh_op_dsp, sh_op_mem};
use opstone::sh::{DspOpcode, InstructionId, Register};
fn reg(id: u32) -> &'static CStr {
    names(16)
        .and_then(|t| t.lookup('r', id))
        .unwrap_or(c"invalid")
}
fn memory(s: &mut Stream, m: sh_op_mem) {
    let r = reg(m.reg).as_ptr();
    match m.address {
        1 => emit!(s, c"@%s", r),
        2 => emit!(s, c"@%s+", r),
        3 => emit!(s, c"@-%s", r),
        4 => emit!(s, c"@(%d,%s)", m.disp as i32, r),
        5 => emit!(s, c"@(%s,%s)", c"r0".as_ptr(), r),
        6 => emit!(s, c"@(%d,%s)", m.disp as i32, c"gbr".as_ptr()),
        7 => emit!(s, c"@(%s,%s)", c"r0".as_ptr(), c"gbr".as_ptr()),
        8 => emit!(s, c"0x%x", m.disp),
        9 => emit!(s, c"@@(%d,%s)", m.disp as i32, c"tbr".as_ptr()),
        _ => (),
    }
}
fn transfer(s: &mut Stream, d: &sh_op_dsp, xy: usize) {
    match d.size {
        16 => s.literal(b".w "),
        32 => s.literal(b".l "),
        _ => (),
    }
    for (i, kind) in d.operand.iter().enumerate() {
        let r = reg(d.r[i]).as_ptr();
        match kind {
            1 => emit!(s, c"@-%s", r),
            2 => emit!(s, c"@%s", r),
            3 => emit!(s, c"@%s+", r),
            4 => emit!(
                s,
                c"@%s+%s",
                r,
                reg(u32::from(Register::R8.0) + xy as u32).as_ptr()
            ),
            5 => emit!(s, c"%s", r),
            _ => (),
        }
        if i == 0 {
            s.literal(b",");
        }
    }
}
fn pair(s: &mut Stream, ops: &[sh_op_dsp], xy: usize) {
    let code = i32::from(b'x') + xy as i32;
    if ops[xy].insn == 1 {
        if ops[0].insn == 1 && ops[1].insn == 1 {
            emit!(s, c"nop%c", code);
        }
    } else {
        emit!(s, c"mov%c", code);
        transfer(s, &ops[xy], xy);
    }
    if xy == 0 {
        s.literal(b" ");
    }
}
fn dsp(s: &mut Stream, detail: &cs_sh) {
    let ops = detail.operands.map(|v| unsafe { v.__bindgen_anon_1.dsp });
    match detail.op_count {
        1 => {
            s.literal(b"movs");
            transfer(s, &ops[0], 0);
        }
        2 => {
            pair(s, &ops, 0);
            pair(s, &ops, 1);
        }
        3 => {
            let d = &ops[2];
            match d.cc {
                2 => s.literal(b"dct "),
                3 => s.literal(b"dcf "),
                _ => (),
            }
            match d.insn {
                7 | 8 => {
                    s.literal(if d.insn == 7 { b"psub " } else { b"padd " });
                    for (i, r) in d.r.iter().enumerate() {
                        emit!(s, c"%s", reg(*r).as_ptr());
                        if i % 3 < 2 {
                            s.literal(b",");
                        }
                        if i == 2 {
                            emit!(s, c" %s ", c"pmuls".as_ptr());
                        }
                    }
                }
                6 => {
                    s.literal(b"pclr");
                    emit!(s, c" %s ", reg(d.r[3]).as_ptr());
                    emit!(s, c"%s ", c"pmuls".as_ptr());
                    for (i, r) in d.r[..3].iter().enumerate() {
                        emit!(s, c"%s", reg(*r).as_ptr());
                        if i < 2 {
                            s.literal(b",");
                        }
                    }
                }
                _ => {
                    s.literal(
                        DspOpcode(d.insn as u8)
                            .name()
                            .unwrap_or("invalid")
                            .as_bytes(),
                    );
                    s.literal(b" ");
                    for i in 0..3 {
                        if d.r[i] != 0 {
                            emit!(s, c"%s", reg(d.r[i]).as_ptr());
                        } else if i == 0 {
                            emit!(s, c"#%d", i32::from(d.imm));
                        }
                        if i < 2 && d.r[i + 1] != 0 {
                            s.literal(b",");
                        }
                    }
                }
            }
            for xy in 0..2 {
                if ops[xy].insn != 1 {
                    s.literal(b" ");
                    pair(s, &ops, xy);
                }
            }
        }
        _ => (),
    }
}
pub(super) fn render(s: &mut Stream, r: &Record) {
    let detail = unsafe { &r.detail.__bindgen_anon_1.sh };
    if r.id == u32::from(InstructionId::DSP.0) {
        dsp(s, detail);
        return;
    }
    s.literal(r.mnemonic.as_bytes());
    s.literal(b" ");
    for (i, op) in detail.operands[..usize::from(detail.op_count)]
        .iter()
        .enumerate()
    {
        if i > 0 {
            s.literal(b",");
        }
        match op.type_ {
            1 => s.literal(reg(unsafe { op.__bindgen_anon_1.reg }).to_bytes()),
            2 => emit!(s, c"#%d", op.__bindgen_anon_1.imm as i32),
            3 => memory(s, unsafe { op.__bindgen_anon_1.mem }),
            _ => (),
        }
    }
}
