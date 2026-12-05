use super::*;

pub(super) fn render(s: &mut Stream, cfg: &crate::Config, r: &Record, bytes: &[u8]) {
    let Some(name) = names(12).and_then(|t| t.lookup('i', r.id)) else {
        return;
    };
    s.literal(name.to_bytes());
    if matches!(name.to_bytes(), b"bbr" | b"bbs" | b"rmb" | b"smb") {
        emit!(s, c"%d", i32::from((bytes[0] >> 4) & 7));
    }
    let d = unsafe { &r.detail.__bindgen_anon_1.mos65xx };
    let prefix = if cfg.syntax == 5 { c"$" } else { c"0x" }.as_ptr();
    if d.am == 2 {
        s.literal(b" a");
        return;
    }
    let fmt = match d.am {
        3 if r.size == 2 => c" #%s%02x",
        3 => c" #%s%04x",
        4 | 16 => c" %s%04x",
        5 | 7 => c" %s%02x",
        6 | 10 => {
            let fmt = if d.am == 6 {
                c" %s%02x, %s%02x"
            } else {
                c" %s%02x, %s%04x"
            };
            emit!(
                s,
                fmt,
                prefix,
                d.operands[0].__bindgen_anon_1.mem,
                prefix,
                d.operands[1].__bindgen_anon_1.mem
            );
            return;
        }
        8 => c" %s%02x, x",
        9 => c" %s%02x, y",
        11 => c" (%s%02x)",
        12 => c" (%s%02x, x)",
        13 => c" (%s%02x), y",
        14 => c" [%s%02x]",
        15 => c" [%s%02x], y",
        17 => c" %s%04x, x",
        18 => c" %s%04x, y",
        19 => c" (%s%04x)",
        20 => c" (%s%04x, x)",
        21 => c" [%s%04x]",
        22 => c" %s%06x",
        23 => c" %s%06x, x",
        24 => c" %s%02x, s",
        25 => c" (%s%02x, s), y",
        _ => return,
    };
    let value = if d.am == 3 {
        u32::from(unsafe { d.operands[0].__bindgen_anon_1.imm })
    } else {
        unsafe { d.operands[0].__bindgen_anon_1.mem }
    };
    emit!(s, fmt, prefix, value);
}
