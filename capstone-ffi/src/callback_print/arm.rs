//! ARM register spellings and punctuation are generally literal. Numeric
//! fragments retain the format selected by the stable opcode's writer recipe.
use super::*;
#[path = "arm_layout.rs"]
mod layout;
use layout::*;

fn number(text: &[u8]) -> Option<(u64, bool, usize)> {
    let hex = text.starts_with(b"0x");
    let prefix = if hex { 2 } else { 0 };
    let len = text[prefix..]
        .iter()
        .take_while(|c| {
            if hex {
                c.is_ascii_hexdigit()
            } else {
                c.is_ascii_digit()
            }
        })
        .count();
    if len == 0 {
        return None;
    }
    let n = u64::from_str_radix(
        std::str::from_utf8(&text[prefix..prefix + len]).ok()?,
        if hex { 16 } else { 10 },
    )
    .ok()?;
    Some((n, hex, prefix + len))
}
fn value32(s: &mut Stream, n: u32, hex: bool, negative: bool, comma: bool, sign_arg: bool) {
    if sign_arg {
        let sign = if negative { c"-" } else { c"" };
        let fmt = match (comma, hex) {
            (true, true) => c", #%s0x%x",
            (true, false) => c", #%s%u",
            (false, true) => c"#%s0x%x",
            (false, false) => c"#%s%u",
        };
        emit!(s, fmt, sign.as_ptr(), n);
    } else {
        let fmt = match (comma, hex, negative) {
            (true, true, true) => c", #-0x%x",
            (true, false, true) => c", #-%u",
            (true, true, false) => c", #0x%x",
            (true, false, false) => c", #%u",
            (false, true, true) => c"#-0x%x",
            (false, false, true) => c"#-%u",
            (false, true, false) => c"#0x%x",
            (false, false, false) => c"#%u",
        };
        emit!(s, fmt, n);
    }
}
// The stable printer creates its operand-access mapping at the first access
// query. Several ARM helpers record access bits directly, whereas registers,
// register lists and most memory helpers consult the shared mapping.
fn map_position(cfg: &crate::Config, r: &Record, flags: u32) -> Option<usize> {
    if flags & VECTOR_MAPPING != 0 {
        return Some(0);
    }
    if !cfg.detail {
        return None;
    }
    let d = unsafe { &r.detail.__bindgen_anon_1.arm };
    let operands = &d.operands[..usize::from(d.op_count)];
    let m = r.mnemonic.as_str();
    // These generated forms print the named status/stack/link register
    // as literal text and append its public operand directly.
    if m.starts_with("srs")
        || cfg.mode & 16 == 0 && m.starts_with("mov") && r.args == "pc, lr"
        || m.starts_with("vmrs") && r.args.starts_with("apsr_nzcv")
        || cfg.mode & 16 == 0 && m.starts_with("bx") && r.args == "lr"
    {
        return None;
    }
    if cfg.mode & 16 == 0
        && ["asr", "lsr", "lsl", "ror", "rrx"]
            .iter()
            .any(|name| m.starts_with(name))
    {
        return None;
    }
    if m.starts_with("ldc") || m.starts_with("stc") {
        return r.args.contains("], ").then(|| r.args.find('[')).flatten();
    }
    if m.starts_with("pl") && r.args.starts_with("[pc") && cfg.mode & 16 != 0 {
        return None;
    }
    if ["mrc", "mcr", "mrrc"]
        .iter()
        .any(|name| m.starts_with(name))
    {
        // The coprocessor number and opcode are rendered before the first
        // general-purpose register of MCR/MRC/MCRR/MRRC.
        return r.args.match_indices(", ").nth(1).map(|(i, _)| i + 2);
    }
    let maps = operands.iter().any(|o| o.type_ == 1 || o.access != 0);
    maps.then_some(0)
}
pub(super) fn render(
    s: &mut Stream,
    cfg: &crate::Config,
    r: &mut Record,
    bytes: &[u8],
    tables: Option<&crate::allocation::Tables>,
) {
    let opcode = crate::translate::writer_uid(cfg.mode, bytes, r.size, r.id);
    let flags = opcode
        .and_then(|u| OPCODES.get(usize::from(u)))
        .copied()
        .unwrap_or(0);
    let map = tables.and_then(|t| map_position(cfg, r, flags).map(|at| (t, at)));
    if let Some((t, 0)) = map {
        t.map(s.heap, 0);
    }
    let has = |bits| flags & bits != 0;
    s.literal(r.mnemonic.as_bytes());
    let a = r.args.as_bytes();
    if a.is_empty() {
        if let Some((_, stem, template)) = ALIASES.iter().find(|(uid, stem, raw)| {
            Some(*uid) == opcode
                && r.mnemonic
                    .trim_end_matches(".w")
                    .strip_prefix(stem)
                    .is_some_and(|cc| {
                        matches!(
                            cc,
                            "" | "eq"
                                | "ne"
                                | "hs"
                                | "lo"
                                | "mi"
                                | "pl"
                                | "vs"
                                | "vc"
                                | "hi"
                                | "ls"
                                | "ge"
                                | "lt"
                                | "gt"
                                | "le"
                                | "al"
                        )
                    })
                && r.mnemonic.ends_with(".w") == raw.ends_with(b".w")
        }) {
            drop(
                s.heap
                    .printer_string(template, template.len() + 1, stem.len()),
            );
        }
        return;
    }
    s.literal(b"\t");
    let mut pos = 0;
    let mut mark = 0;
    let mut hash_count = 0;
    // Unknown M-profile system-register selectors are unsigned byte values
    // emitted without a 0x prefix by the stable MRS/MSR printer.
    if cfg.mode & 32 != 0 {
        if let Some((first, second)) = r.args.split_once(", ") {
            let raw = if r.mnemonic.starts_with("msr") {
                Some((0, first))
            } else if r.mnemonic.starts_with("mrs") {
                Some((first.len() + 2, second))
            } else {
                None
            };
            if let Some((at, v)) = raw {
                if let Ok(sysm) = u8::from_str_radix(v, 16) {
                    s.literal(&a[..at]);
                    let fmt = if sysm > 9 { c"%x" } else { c"%u" };
                    emit!(s, fmt, u32::from(sysm));
                    mark = at + v.len();
                    pos = mark;
                }
            }
        }
    }
    while pos < a.len() {
        if let Some((t, at)) = map {
            if at != 0 && pos == at {
                t.map(s.heap, 0);
            }
        }
        let c = a[pos];
        if c == b'#' {
            let start = pos;
            let neg = a.get(pos + 1) == Some(&b'-');
            let off = pos + 1 + usize::from(neg);
            let Some((val, hex, n)) = number(&a[off..]) else {
                pos += 1;
                continue;
            };
            let end = off + n;
            hash_count += 1;
            if (has(FLOAT) || r.mnemonic.starts_with("vmov") && r.mnemonic.contains(".f"))
                && r.args[off..].starts_with(|c: char| c.is_ascii_digit())
            {
                let more = a[off..]
                    .iter()
                    .take_while(|&&c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'+' | b'-'))
                    .count();
                if let Ok(v) = r.args[start + 1..off + more].parse::<f64>() {
                    s.literal(&a[mark..start]);
                    emit!(s, c"#%e", v);
                    pos = off + more;
                    mark = pos;
                    continue;
                }
            }
            if has(TABLE_BRANCH_HALFWORD | BARRIER)
                || has(FIXED_IMMEDIATE) && val == 0
                || has(CONSTANT_ROTATE) && a[..start].ends_with(b"ror ")
                || has(NEG_ZERO) && val == 0 && neg
            {
                pos = end;
                continue;
            }
            if has(MODIFIED) && a[end..].starts_with(b", #") {
                if let Some((rot, _, other)) = number(&a[end + 3..]) {
                    s.literal(&a[mark..start]);
                    emit!(s, c"#%u, #%u", val as u32, rot as u32);
                    pos = end + 3 + other;
                    mark = pos;
                    continue;
                }
            }
            let bracket = a[..start].iter().rposition(|&c| c == b'[');
            let in_address = bracket.is_some_and(|i| !a[i..start].contains(&b']'));
            let thumb_literal = cfg.mode & 16 != 0
                && !r.mnemonic.starts_with("ldrd")
                && r.args.contains("[pc, ")
                && (r.mnemonic.starts_with("ldr") || r.mnemonic.starts_with("pl"));
            let comma = (!thumb_literal && in_address && has(COMMA_MEMORY | COMMA_SIGN_MEMORY)
                || has(BITFIELD) && hash_count > 1)
                && a[mark..start].ends_with(b", ");
            let glued_shift = if has(COMBINED_SHIFT) && a[mark..start].ends_with(b", lsl ") {
                Some(if hex { c", lsl #0x%x" } else { c", lsl #%u" })
            } else if has(COMBINED_SHIFT) && a[mark..start].ends_with(b", asr ") {
                Some(if hex { c", asr #0x%x" } else { c", asr #%u" })
            } else {
                None
            };
            if let Some(fmt) = glued_shift {
                s.literal(&a[mark..start - 6]);
                emit!(s, fmt, val as u32);
            } else {
                s.literal(&a[mark..start - if comma { 2 } else { 0 }]);
                if has(WIDE)
                    || r.mnemonic.contains(".i")
                        && ["vmov", "vmvn", "vbic", "vorr"]
                            .iter()
                            .any(|name| r.mnemonic.starts_with(name))
                {
                    let long = cfg!(all(
                        target_pointer_width = "64",
                        not(target_family = "windows"),
                        not(target_vendor = "apple")
                    ));
                    let fmt = match (hex, long) {
                        (true, true) => c"#0x%lx",
                        (true, false) => c"#0x%llx",
                        (false, true) => c"#%lu",
                        (false, false) => c"#%llu",
                    };
                    emit!(s, fmt, val);
                } else {
                    let shift = has(SHIFT_DECIMAL)
                        && [b"lsl ".as_slice(), b"lsr ", b"asr ", b"ror "]
                            .iter()
                            .any(|suffix| a[..start].ends_with(suffix));
                    let signed = has(SIGN_MEMORY | COMMA_SIGN_MEMORY) && !shift;
                    value32(s, val as u32, hex, neg, comma, signed);
                }
            }
            mark = end;
            pos = end;
            continue;
        }
        let starts = a.get(pos + 1).is_some_and(|v| v.is_ascii_digit());
        if starts && matches!(c, b'[' | b'{' | b':' | b'p' | b'c') {
            let Some((val, hex, n)) = number(&a[pos + 1..]) else {
                pos += 1;
                continue;
            };
            let mut end = pos + 1 + n;
            let fmt = match c {
                b'[' if has(LANE) && a.get(end) == Some(&b']') => {
                    end += 1;
                    Some(if hex { c"[0x%x]" } else { c"[%u]" })
                }
                b'[' if has(PLAIN_LANE) && a.get(end) == Some(&b']') => {
                    s.literal(&a[mark..=pos]);
                    mark = pos + 1;
                    Some(if hex { c"0x%x" } else { c"%u" })
                }
                b'{' if has(COPTION) && a.get(end) == Some(&b'}') => {
                    end += 1;
                    Some(if hex { c"{0x%x}" } else { c"{%u}" })
                }
                b':' => Some(if hex { c":0x%x" } else { c":%u" }),
                b'p' if has(CPNUM) => Some(c"p%u"),
                b'c' if has(CPNUM) => Some(c"c%u"),
                _ => None,
            };
            if let Some(fmt) = fmt {
                if mark <= pos {
                    s.literal(&a[mark..pos]);
                }
                emit!(s, fmt, val as u32);
                mark = end;
                pos = end;
                continue;
            }
        }
        pos += 1;
    }
    s.literal(&a[mark..]);
    if cfg.detail
        && s.buf[..s.len]
            .iter()
            .take_while(|&&b| b != 0)
            .any(|&b| b as u8 == b'!')
    {
        // The stable post-printer observes substitutions containing a bang.
        let arm = unsafe { &mut r.detail.__bindgen_anon_1.arm };
        if !r.args.contains('!') {
            arm.post_index = false;
        }
        arm.writeback = true;
    }
}
