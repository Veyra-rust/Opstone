use super::*;
pub(super) fn render(s: &mut Stream, cfg: &crate::Config, r: &Record) {
    let table = if cfg.mode & 1 == 0 {
        names(14).unwrap()
    } else {
        &crate::translate::BPF_EXTENDED
    };
    let name = table.lookup('i', r.id).unwrap();
    emit!(s, name);
    let detail = unsafe { &r.detail.__bindgen_anon_1.bpf };
    for (n, op) in detail
        .operands
        .iter()
        .take(detail.op_count.into())
        .enumerate()
    {
        emit!(s, if n == 0 { c"\t" } else { c", " });
        let v = &op.__bindgen_anon_1;
        match op.type_ {
            1 => emit!(s, table.lookup('r', u32::from(v.reg)).unwrap()),
            2 => emit!(s, hex64(), v.imm),
            3 => emit!(s, c"+0x%x", v.off),
            4 => {
                let m = unsafe { v.mem };
                emit!(s, c"[");
                if m.base != 0 {
                    emit!(s, table.lookup('r', m.base).unwrap());
                }
                if m.disp != 0 {
                    if m.base != 0 {
                        emit!(s, c"+");
                    }
                    emit!(s, c"0x%x", m.disp);
                }
                if m.base == 0 && m.disp == 0 {
                    emit!(s, c"0x0");
                }
                emit!(s, c"]");
            }
            5 => emit!(s, c"m[0x%x]", v.mmem),
            6 => emit!(s, c"4*([0x%x]&0xf)", v.msh),
            7 => emit!(s, c"#len"),
            _ => emit!(s, c"invalid"),
        }
    }
}
