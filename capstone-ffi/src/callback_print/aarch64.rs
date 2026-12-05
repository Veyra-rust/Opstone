//! Recreate the released ARM64 writer's literal and formatted fragments.
use super::*;
use std::ffi::CString;
#[rustfmt::skip]
mod generated;
use generated::{Helper, Part};

// Little-endian u16 offsets and tokens; both tables are checked during generation.
const DATA: &[u8] = include_bytes!("aarch64/programs.bin");
fn u16_at(data: &[u8]) -> usize {
    usize::from(u16::from_le_bytes([data[0], data[1]]))
}
fn entries((offsets, items): (usize, usize), n: usize) -> &'static [u8] {
    let ix = offsets + 2 * n;
    &DATA[items + 2 * u16_at(&DATA[ix..])..items + 2 * u16_at(&DATA[ix + 2..])]
}
pub(super) fn render(out: &mut Stream, r: &Record, word: u32) {
    let text = if r.args.is_empty() {
        r.mnemonic.clone()
    } else {
        format!("{} {}", r.mnemonic, r.args)
    };
    let Some((id, name)) = opstone::aarch64::capstone5_encoding(word) else {
        out.literal(text.as_bytes());
        return;
    };
    if special(out, r, name) {
        return;
    }
    for choice in entries(generated::CHOICES, usize::from(id))
        .as_chunks::<4>()
        .0
    {
        let program = entries(generated::PROGRAMS, u16_at(choice));
        let mut captures = Vec::new();
        if capture(program, &text, &mut captures) {
            let alias = u16_at(&choice[2..]).checked_sub(1).and_then(|offset| {
                let bytes = DATA.get(generated::ALIAS_STRINGS + offset..)?;
                Some(&bytes[..bytes.iter().position(|&c| c == 0)?])
            });
            // The generated printer owns two copies of the original template.
            // Its second copy becomes the mnemonic returned to the caller.
            let copies = alias.map(|s| {
                let end = s
                    .iter()
                    .position(|v| matches!(v, b' ' | b'\t' | b'$'))
                    .unwrap_or(s.len());
                let source = out.heap.printer_string(s, s.len() + 1, s.len());
                let name = out.heap.printer_string(s, s.len() + 1, end);
                (source, name)
            });
            for (part, s) in program.as_chunks::<2>().0.iter().zip(captures) {
                match generated::TOKENS[u16_at(part)] {
                    Part::L(_) => out.literal(s.as_bytes()),
                    Part::H(h) => render_helper(out, h, s, name),
                }
            }
            drop(copies);
            return;
        }
    }
    out.literal(text.as_bytes());
}

fn capture<'a>(p: &[u8], s: &'a str, dst: &mut Vec<&'a str>) -> bool {
    let Some((ix, tail)) = p.split_at_checked(2) else {
        return s.is_empty();
    };
    match &generated::TOKENS[u16_at(ix)] {
        Part::L(l) => {
            let Some(t) = s.strip_prefix(l) else {
                return false;
            };
            dst.push(&s[..s.len() - t.len()]);
            if capture(tail, t, dst) {
                return true;
            }
            dst.pop();
        }
        Part::H(h) => {
            // The canonical operand text bounds each helper's token; alias alternatives can use different helpers.
            for n in (0..=s.len()).rev() {
                let (v, rest) = s.split_at(n);
                if let Some(Part::L(l)) = tail.get(..2).map(|t| generated::TOKENS[u16_at(t)]) {
                    if !rest.starts_with(l) {
                        continue;
                    }
                }
                if (tail.is_empty() && !rest.is_empty()) || !valid(*h, v) {
                    continue;
                }
                dst.push(v);
                if capture(tail, rest, dst) {
                    return true;
                }
                dst.pop();
            }
        }
    }
    false
}

fn atom(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
fn numeric(s: &str) -> Option<u64> {
    let v = s.trim_start_matches('#').trim_start_matches('-');
    if v.is_empty() {
        return None;
    }
    if let Some(h) = v.strip_prefix("0x") {
        u64::from_str_radix(h, 16).ok()
    } else {
        v.parse().ok()
    }
}
fn shift(s: &str) -> bool {
    let fields = s.strip_prefix(", ").unwrap_or(s);
    let kind = fields.split(' ').next().unwrap_or("");
    matches!(
        kind,
        "lsl"
            | "lsr"
            | "asr"
            | "msl"
            | "ror"
            | "sxtb"
            | "sxth"
            | "sxtw"
            | "sxtx"
            | "uxtb"
            | "uxth"
            | "uxtw"
            | "uxtx"
    ) && fields
        .split_once(' ')
        .is_none_or(|(_, n)| numeric(n).is_some())
}
fn valid(h: Helper, s: &str) -> bool {
    use Helper::*;
    match h {
        AddSubImm | Imm8OptLsl32 | Imm8OptLsl64 => {
            let (v, t) = s.split_once(", ").unwrap_or((s, ""));
            numeric(v).is_some() && (t.is_empty() || shift(t))
        }
        AdrpLabel | AlignedLabel | ComplexRotationOp | Imm | ImmHex | ImmScale | LogicalImm32
        | LogicalImm64 | MatrixIndex | SImm | SVELogicalImm16 | SVELogicalImm32
        | SVELogicalImm64 | SIMDType10Operand | UImm12Offset => numeric(s).is_some(),
        Shifter | ArithExtend => s.is_empty() || s.starts_with(", ") && shift(s),
        ExtendedRegister | ShiftedRegister | RegWithShiftExtend => {
            let (reg, t) = s.split_once(", ").unwrap_or((s, ""));
            !reg.is_empty() && reg.split('.').all(atom) && (t.is_empty() || shift(t))
        }
        MemExtend => shift(s),
        VectorIndex => s
            .strip_prefix('[')
            .and_then(|v| v.strip_suffix(']'))
            .and_then(numeric)
            .is_some(),
        MatrixTileList | TypedVectorList => {
            s.starts_with('{') && s.ends_with('}') && !s.contains("},")
        }
        GPRSeqPairsClassOperand => s.split_once(", ").is_some_and(|(a, b)| atom(a) && atom(b)),
        SVERegOp => atom(s),
        SVERegOpB | SVERegOpH | SVERegOpS | SVERegOpD | SVERegOpQ => {
            let expect = match h {
                SVERegOpB => "b",
                SVERegOpH => "h",
                SVERegOpS => "s",
                SVERegOpD => "d",
                _ => "q",
            };
            s.split_once('.')
                .is_some_and(|(a, b)| atom(a) && b == expect)
        }
        FPImmOperand => s
            .strip_prefix('#')
            .is_some_and(|t| t.parse::<f64>().is_ok()),
        ExactFPImm => s.parse::<f64>().is_ok(),
        Operand | PostIncOperand | SystemPStateField | PSBHintOp | BTIHintOp | BarrierOption
        | BarriernXSOption | SVEPattern => atom(s) || s.starts_with('#') && numeric(s).is_some(),
        PrefetchOp => s.is_empty() || atom(s) || s.starts_with('#') && numeric(s).is_some(),
        MatrixTile | MatrixTileVector => s.split('.').all(atom),
        _ => atom(s),
    }
}

fn c(s: &str) -> CString {
    CString::new(s).expect("ARM64 instruction tokens contain no NUL")
}
fn number(out: &mut Stream, s: &str, wide: bool) {
    let Some(v) = numeric(s) else {
        out.literal(s.as_bytes());
        return;
    };
    let bang = s.starts_with('#');
    let neg = s.contains('-');
    let hex = s.contains("0x");
    if wide {
        // PRIu64/PRIx64 use long long on Apple and Windows, long on LP64 Unix.
        let long = cfg!(all(
            target_pointer_width = "64",
            not(target_vendor = "apple"),
            not(target_family = "windows")
        ));
        let fmt = match (bang, neg, hex, long) {
            (true, false, false, true) => c"#%lu",
            (true, false, false, false) => c"#%llu",
            (true, true, false, true) => c"#-%lu",
            (true, true, false, false) => c"#-%llu",
            (true, false, true, true) => c"#0x%lx",
            (true, false, true, false) => c"#0x%llx",
            (true, true, true, true) => c"#-0x%lx",
            (true, true, true, false) => c"#-0x%llx",
            (false, false, false, true) => c"%lu",
            (false, false, false, false) => c"%llu",
            (false, true, false, true) => c"-%lu",
            (false, true, false, false) => c"-%llu",
            (false, false, true, true) => c"0x%lx",
            (false, false, true, false) => c"0x%llx",
            (false, true, true, true) => c"-0x%lx",
            (false, true, true, false) => c"-0x%llx",
        };
        emit!(out, fmt, v);
    } else {
        let fmt = match (bang, neg, hex) {
            (true, false, false) => c"#%u",
            (true, true, false) => c"#-%u",
            (true, false, true) => c"#0x%x",
            (true, true, true) => c"#-0x%x",
            (false, false, false) => c"%u",
            (false, true, false) => c"-%u",
            (false, false, true) => c"0x%x",
            (false, true, true) => c"-0x%x",
        };
        emit!(out, fmt, v as u32);
    }
}

fn render_shift(out: &mut Stream, s: &str, extend: bool) {
    if s.is_empty() {
        return;
    }
    let s = s.trim_start_matches(", ");
    let (kind, n) = s.split_once(' ').unwrap_or((s, ""));
    let k = c(kind);
    if extend && kind == "lsl" {
        out.literal(b", lsl ");
        number(out, n, false);
    } else if extend {
        emit!(out, c", %s", k.as_ptr());
        if !n.is_empty() {
            out.literal(b" ");
            number(out, n, false)
        }
    } else {
        emit!(out, c", %s ", k.as_ptr());
        number(out, n, false);
    }
}
fn memory_extend(out: &mut Stream, s: &str) {
    let (kind, v) = s.split_once(' ').unwrap_or((s, ""));
    let bytes = kind.as_bytes();
    if kind == "lsl" {
        out.literal(b"lsl")
    } else if bytes.len() == 4 {
        emit!(out, c"%cxt%c", i32::from(bytes[0]), i32::from(bytes[3]));
    }
    if let Some(n) = numeric(v) {
        emit!(out, c" #%u", n as u32);
    }
}
fn sve_reg(out: &mut Stream, s: &str) {
    if let Some((reg, suffix)) = s.split_once('.') {
        out.literal(reg.as_bytes());
        emit!(out, c".%c", i32::from(suffix.as_bytes()[0]));
    } else {
        out.literal(s.as_bytes())
    }
}
fn vector_list(out: &mut Stream, s: &str) {
    let inside = s.trim_start_matches('{').trim_end_matches('}');
    let Some((_, suffix)) = inside.split(", ").next().and_then(|r| r.split_once('.')) else {
        out.literal(s.as_bytes());
        return;
    };
    let Some((kind, lanes)) = suffix.as_bytes().split_last() else {
        return;
    };
    let mut fmt = [0 as c_char; 32];
    // TypedVectorList first formats the layout into a private 32-byte buffer.
    if lanes.is_empty() {
        unsafe {
            call_format(
                out.current_formatter(),
                fmt.as_mut_ptr(),
                32,
                c".%c".as_ptr(),
                i32::from(*kind),
            )
        };
    } else {
        let n = std::str::from_utf8(lanes)
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        unsafe {
            call_format(
                out.current_formatter(),
                fmt.as_mut_ptr(),
                32,
                c".%u%c".as_ptr(),
                n,
                i32::from(*kind),
            )
        };
    }
    fmt[31] = 0;
    out.literal(b"{");
    for (i, item) in inside.split(", ").enumerate() {
        if i != 0 {
            out.literal(b", ");
        }
        let reg = c(item.split('.').next().unwrap_or(item));
        emit!(out, c"%s%s", reg.as_ptr(), fmt.as_ptr());
    }
    out.literal(b"}");
}
fn system_register(out: &mut Stream, s: &str) {
    let parts = s.split('_').collect::<Vec<_>>();
    if parts.len() == 5
        && parts[0].starts_with('s')
        && parts[2].starts_with('c')
        && parts[3].starts_with('c')
    {
        let vals = [
            &parts[0][1..],
            parts[1],
            &parts[2][1..],
            &parts[3][1..],
            parts[4],
        ]
        .map(c);
        let mut scratch = [0 as c_char; 128];
        unsafe {
            call_format(
                out.current_formatter(),
                scratch.as_mut_ptr(),
                128,
                c"s%s_%s_c%s_c%s_%s".as_ptr(),
                vals[0].as_ptr(),
                vals[1].as_ptr(),
                vals[2].as_ptr(),
                vals[3].as_ptr(),
                vals[4].as_ptr(),
            );
        }
        scratch[127] = 0;
        out.literal(unsafe { CStr::from_ptr(scratch.as_ptr()) }.to_bytes());
    } else {
        out.literal(s.as_bytes());
    }
}
fn render_helper(out: &mut Stream, h: Helper, s: &str, opcode: &str) {
    use Helper::*;
    // The matrix tile writer inserts h/v before the dot in a scratch string.
    let _matrix = if h == Helper::MatrixTileVector {
        out.heap.printer_string(s.as_bytes(), s.len() + 2, s.len())
    } else {
        None
    };
    match h {
        TypedVectorList => vector_list(out, s),
        SVERegOp | SVERegOpB | SVERegOpH | SVERegOpS | SVERegOpD | SVERegOpQ => sve_reg(out, s),
        SysCROperand => {
            let n = s.trim_start_matches('c').parse::<u32>().unwrap_or(0);
            emit!(out, c"c%u", n);
        }
        FPImmOperand => {
            let n = s.trim_start_matches('#').parse::<f64>().unwrap_or(0.0);
            emit!(out, c"#%.8f", n);
        }
        GPRSeqPairsClassOperand => {
            if let Some((a, b)) = s.split_once(", ") {
                emit!(out, c"%s, %s", c(a).as_ptr(), c(b).as_ptr());
            }
        }
        ArithExtend | Shifter => render_shift(out, s, h == ArithExtend),
        ExtendedRegister | ShiftedRegister | RegWithShiftExtend => {
            let (reg, sh) = s.split_once(", ").unwrap_or((s, ""));
            if h == RegWithShiftExtend {
                sve_reg(out, reg);
            } else {
                out.literal(reg.as_bytes());
            }
            if !sh.is_empty() {
                if h == RegWithShiftExtend {
                    out.literal(b", ");
                    memory_extend(out, sh);
                } else {
                    render_shift(out, sh, h == ExtendedRegister);
                }
            }
        }
        MemExtend => memory_extend(out, s),
        AddSubImm | Imm8OptLsl32 | Imm8OptLsl64 => {
            let (v, t) = s.split_once(", ").unwrap_or((s, ""));
            number(out, v, h == Imm8OptLsl64 && t.is_empty());
            if !t.is_empty() {
                render_shift(out, t, false);
            }
        }
        VectorIndex => {
            out.literal(b"[");
            number(out, &s[1..s.len() - 1], false);
            out.literal(b"]");
        }
        SIMDType10Operand => {
            emit!(out, c"#%#016llx", numeric(s).unwrap_or(0));
        }
        MSRSystemRegister | MRSSystemRegister => system_register(out, s),
        Imm | ImmHex | ComplexRotationOp | UImm12Offset | ImmScale | SImm | AdrpLabel
        | AlignedLabel | SVELogicalImm64 | MatrixIndex => number(out, s, true),
        LogicalImm64 => number(
            out,
            s,
            !(matches!(
                opcode,
                "ANDXri" | "EORXri" | "ORRXri" | "AND_ZI" | "EOR_ZI" | "ORR_ZI"
            ) && !s.contains("0x")),
        ),
        SVELogicalImm32 => {
            let v = numeric(s).unwrap_or(0);
            number(out, s, v > u64::from(u32::MAX));
        }
        SVELogicalImm16 | LogicalImm32 => number(out, s, false),
        PostIncOperand | SystemPStateField | PSBHintOp | BTIHintOp | BarrierOption
        | BarriernXSOption | SVEPattern | PrefetchOp
            if s.starts_with('#') =>
        {
            number(out, s, false)
        }
        Operand if s.starts_with('#') => number(out, s, true),
        _ => out.literal(s.as_bytes()),
    }
}

fn special(out: &mut Stream, r: &Record, op: &str) -> bool {
    let m = r.mnemonic.as_str();
    let args = r.args.split(", ").collect::<Vec<_>>();
    match op {
        "SYSxt" if m != "sys" => {
            emit!(out, c"%s\t%s", c(m).as_ptr(), c(args[0]).as_ptr());
            if args.len() == 2 {
                emit!(out, c", %s", c(args[1]).as_ptr());
            }
        }
        "MOVNXi" | "MOVNWi" | "MOVZXi" | "MOVZWi" | "ORRXri" | "ORRWri"
            if m == "mov" && args.len() == 2 =>
        {
            emit!(out, c"mov\t%s, ", c(args[0]).as_ptr());
            number(out, args[1], true);
        }
        "SBFMXri" | "SBFMWri" | "UBFMXri" | "UBFMWri" if args.len() >= 2 => {
            if args.len() == 2 {
                emit!(
                    out,
                    c"%s\t%s, %s",
                    c(m).as_ptr(),
                    c(args[0]).as_ptr(),
                    c(args[1]).as_ptr()
                );
            } else {
                emit!(
                    out,
                    c"%s\t%s, %s, ",
                    c(m).as_ptr(),
                    c(args[0]).as_ptr(),
                    c(args[1]).as_ptr()
                );
                for (i, n) in args[2..].iter().enumerate() {
                    if i != 0 {
                        out.literal(b", ");
                    }
                    number(out, n, false);
                }
            }
        }
        "BFMXri" | "BFMWri" if args.len() >= 3 => {
            let from = if m == "bfc" {
                emit!(out, c"bfc\t%s, ", c(args[0]).as_ptr());
                1
            } else {
                let fmt = if m == "bfi" {
                    c"bfi\t%s, %s, "
                } else {
                    c"bfxil\t%s, %s, "
                };
                emit!(out, fmt, c(args[0]).as_ptr(), c(args[1]).as_ptr());
                2
            };
            for (j, n) in args[from..].iter().enumerate() {
                if j != 0 {
                    out.literal(b", ");
                }
                number(out, n, false);
            }
        }
        _ => return false,
    }
    true
}
