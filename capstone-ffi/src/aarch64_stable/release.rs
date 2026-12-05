//! ARM64 5.0.9 printer operand rules for scalable-vector, matrix and memory instructions.
use super::*;
fn drop_op(d: &mut cs_arm64, pos: usize) {
    let n = usize::from(d.op_count);
    if pos < n {
        d.operands.copy_within(pos + 1..n, pos);
        d.op_count -= 1;
    }
}
fn raw_op(kind: u32, value: u32) -> cs_arm64_op {
    // The C detail buffer starts zeroed, including inactive bytes of the operand union.
    let mut o: cs_arm64_op = unsafe { std::mem::zeroed() };
    o.vector_index = -1;
    o.type_ = kind;
    match kind {
        ARM64_OP_IMM | ARM64_OP_CIMM => o.__bindgen_anon_1.imm = i64::from(value),
        ARM64_OP_MEM => {
            o.__bindgen_anon_1.mem = arm64_op_mem {
                base: value,
                index: 0,
                disp: 0,
            }
        }
        _ => o.__bindgen_anon_1.reg = value,
    }
    o
}
fn spelling(code: u32, sve: bool) -> Option<String> {
    let class = match (sve, code >> 3) {
        (_, 0) => "pld",
        (true, 1) | (false, 2) => "pst",
        (false, 1) => "pli",
        _ => return None,
    };
    let level = (code >> 1 & 3) + 1;
    (level <= 3).then(|| {
        format!(
            "{class}l{level}{}",
            if code & 1 == 0 { "keep" } else { "strm" }
        )
    })
}
/// These HINT immediates gained additional mnemonic aliases after 5.0.9.
pub(super) fn plain_hint(op: &str, word: u32) -> bool {
    op == "HINT" && matches!((word >> 5) & 127, 19 | 22 | 39 | 40)
}

pub(super) fn finish(r: &mut Record, i: &a64::Instruction, op: &str, w: u32, recipe: u8) {
    let d = unsafe { &mut r.detail.__bindgen_anon_1.arm64 };
    let m = r.mnemonic.as_str();
    let n = usize::from(d.op_count);
    let prefetch = matches!(m, "prfm" | "prfum" | "prfb" | "prfh" | "prfw" | "prfd");
    if prefetch {
        let sve = m.len() == 4 && m != "prfm";
        let code = if sve { w & 15 } else { w & 31 };
        if let Some((_, tail)) = r.args.split_once(',') {
            r.args = format!("{},{}", spelling(code, sve).unwrap_or_default(), tail);
        }
        if sve && n > 0 {
            drop_op(d, 0);
        }
    }
    if matches!(m, "bti" | "psb") {
        // The 5.0.9 custom alias printer adds the spelling to SStream only.
        d.op_count = 0;
    }
    if plain_hint(op, w) {
        let selector = (w >> 5) & 127;
        r.mnemonic = "hint".to_string();
        r.id = A64.id("hint").unwrap();
        r.args = format!("#{selector:#x}");
        d.op_count = 1;
        d.operands[0] = raw_op(ARM64_OP_IMM, selector);
        return;
    }
    if m == "st64b" || m == "ld64b" || matches!(m, "st64bv" | "st64bv0") {
        drop_op(d, usize::from(n > 2));
    }
    if op.starts_with("CPY") && !op.contains('_') && n == 2 {
        let mem = unsafe { d.operands[0].__bindgen_anon_1.mem };
        let third = d.operands[1];
        d.operands[0] = raw_op(ARM64_OP_REG, mem.base);
        d.operands[1] = raw_op(0, 0);
        d.operands[2] = raw_op(ARM64_OP_MEM, mem.index);
        d.operands[3] = third;
        d.op_count = 4;
        d.writeback = false;
    }
    if m.starts_with("set") && r.args.starts_with('[') && n == 3 {
        let base = unsafe { d.operands[0].__bindgen_anon_1.mem.base };
        d.operands.copy_within(1..3, 2);
        d.operands[0] = raw_op(ARM64_OP_REG, base);
        d.operands[1] = raw_op(0, 0);
        d.op_count = 4;
        d.writeback = false;
    }
    {
        let len = usize::from(d.op_count);
        if let Some(pos) = d.operands[..len]
            .iter()
            .position(|o| o.type_ == ARM64_OP_MEM)
        {
            let orig = d.operands[pos];
            let mem = unsafe { orig.__bindgen_anon_1.mem };
            if (247..279).contains(&mem.base) && len < 8 {
                d.operands.copy_within(pos + 1..len, pos + 2);
                d.operands[pos] = raw_op(ARM64_OP_REG, mem.base);
                let mut invalid = raw_op(0, mem.index);
                invalid.shift = orig.shift;
                invalid.ext = orig.ext;
                d.operands[pos + 1] = invalid;
                d.op_count += 1;
            }
        }
    }
    let n = usize::from(d.op_count);
    if op.contains("PiI") || op.contains("PiWdI") {
        // printSVEPattern and printGPR64as32 add text only. Only the multiplier is an operand.
        if r.args.contains("mul #") {
            d.operands[1] = raw_op(ARM64_OP_IMM, (w >> 16 & 15) + 1);
            d.op_count = 2;
        } else {
            d.op_count = 1;
        }
    } else if op.starts_with("PTRUE") {
        let mut pos = 1;
        while pos < usize::from(d.op_count) {
            let o = &d.operands[pos];
            if o.type_ == ARM64_OP_SYS
                || o.type_ == ARM64_OP_REG && op.contains("PiWdI")
                || (o.type_ == ARM64_OP_IMM
                    && !r.args.contains("mul #")
                    && !r.args.contains("mul, #"))
            {
                drop_op(d, pos);
            } else {
                pos += 1;
            }
        }
    } else if op.contains("_XPWd") && n == 3 {
        drop_op(d, 2);
    }
    if recipe & (IMM8_SHIFT | EXACT_FLOAT) != 0 && n > 0 {
        drop_op(d, n - 1);
        if recipe & EXACT_FLOAT != 0 {
            r.args = r.args.replace(", #", ", ");
        } else if let Some((lhs, _)) = r
            .args
            .rsplit_once(", #")
            .filter(|_| !r.args.contains("lsl"))
        {
            let val = ((w >> 5) & 255) << ((w >> 13 & 1) * 8);
            r.args = format!("{lhs}, #{}", uint(u64::from(val)));
        }
    }
    if op == "ZERO_M" {
        // The table has complete, halfword and word aliases when both mask nibbles repeat.
        let mask = w & 255;
        d.op_count = 0;
        if mask & 15 != mask >> 4 {
            for bit in 0..8 {
                if mask >> bit & 1 != 0 {
                    d.operands[usize::from(d.op_count)] = raw_op(ARM64_OP_REG, 280 + bit);
                    d.op_count += 1;
                }
            }
        }
    }
    if recipe & ROTATION != 0 {
        if let Some((before, angle)) = r.args.rsplit_once(", #") {
            if let Some(a) = angle.parse::<u32>().ok().filter(|&a| a > 9) {
                r.args = format!("{before}, #{a:#x}");
            }
        }
    }
    if m == "movk" && !r.args.contains("lsl") && n >= 2 {
        d.operands[1].shift.type_ = 0;
    }
    if op.starts_with("EXTR") && m == "ror" && n == 2 {
        d.operands[2] = raw_op(ARM64_OP_IMM, w >> 10 & 63);
        d.op_count = 3;
    }
    if op == "DSBnXS" && d.op_count == 1 {
        d.operands[0].type_ = ARM64_OP_BARRIER;
    }
    if op == "TSB" {
        d.op_count = 0;
    }
    if matches!(op, "DUPM_ZI" | "ORR_ZI" | "AND_ZI" | "EOR_ZI") {
        if let Some(a64::Operand {
            value: a64::OperandValue::Immediate(v),
            ..
        }) = i.operands.last()
        {
            if let Some((lhs, _)) = r.args.rsplit_once(", #") {
                let suffix = lhs
                    .split(',')
                    .next()
                    .and_then(|s| s.as_bytes().last())
                    .copied();
                let full = match suffix {
                    Some(b'b') => u64::from(*v as u8) * 0x0101010101010101,
                    Some(b'h') => u64::from(*v as u16) * 0x0001000100010001,
                    Some(b's') => u64::from(*v as u32) * 0x0000000100000001,
                    _ => *v as u64,
                };
                let out = if m == "mov" {
                    match suffix {
                        Some(b'h') => u64::from(full as i16 as u32),
                        Some(b's') if u32::from(full as u16) == full as u32 => {
                            u64::from(full as i16 as u32)
                        }
                        _ => full,
                    }
                } else if suffix == Some(b'd') {
                    full
                } else {
                    u64::from(full as u32)
                };
                let sign =
                    op == "DUPM_ZI" && m != "mov" && suffix == Some(b'd') && (out as i64) < 0;
                r.args = format!(
                    "{lhs}, #{}{}",
                    if sign { "-" } else { "" },
                    uint(if sign { out.wrapping_neg() } else { out })
                );
                if d.op_count > 1 && m != "mov" {
                    d.operands[usize::from(d.op_count) - 1].__bindgen_anon_1.imm = out as i64;
                }
            }
        }
    }
    if op == "DUPM_ZI" && m == "mov" {
        d.op_count = 1;
        d.operands[0].vas = 0;
    }
    if op.starts_with("INSERT_MXIPZ")
        || op.starts_with("EXTRACT_ZPMXI")
        || matches!(op, "UMOVvi32_idx0" | "UMOVvi64_idx0")
    {
        for o in &mut d.operands[..n] {
            o.vas = 0;
        }
    }
    let vas = match op.as_bytes().last() {
        Some(b'B') => 4,
        Some(b'H') => 8,
        Some(b'S') => 11,
        Some(b'D') => 13,
        Some(b'Q') => 14,
        _ => 0,
    };
    if m == "fmov" && (op.starts_with("FCPY_") || op.starts_with("FDUP_")) {
        d.operands[0].vas = vas;
    }
    if m == "mov" && op.starts_with("DUP_ZZI_") {
        d.operands[0].vas = vas;
        d.operands[1].vas = vas;
    }
    if matches!(m, "mov" | "movs" | "not" | "nots") {
        match op {
            "ORR_PPzPP" | "ORRS_PPzPP" => {
                d.operands[0].vas = 4;
                d.operands[1].vas = 4;
            }
            "AND_PPzPP" | "ANDS_PPzPP" | "EOR_PPzPP" | "EORS_PPzPP" | "SEL_PPPP" => {
                d.operands[0].vas = 4;
                d.operands[2].vas = 4;
            }
            s if s.starts_with("SEL_ZPZZ_") => {
                d.operands[0].vas = vas;
                d.operands[2].vas = vas;
            }
            _ => {}
        }
    }
    let vec_generic = op != "DUPM_ZI"
        && recipe & (SIGNED_IMM | IMM8_SHIFT | SVE_REGISTER) == SVE_REGISTER
        && (op.contains("ZI") || op.starts_with("INDEX_"))
        && !r.args.contains('[');
    let scalar_post = op.ends_with("post") && (op.starts_with("LDR") || op.starts_with("STR"));
    if vec_generic || scalar_post || matches!(op, "ADDVL_XXI" | "ADDPL_XXI" | "RDVLI_XI") {
        r.args = unsigned_operands(&r.args);
    }
    if let Some((range, tail)) = r
        .args
        .strip_prefix("{z")
        .and_then(|args| args.split_once('}'))
    {
        if let Some((first, last)) = range.split_once(" - z") {
            if let (Some((first, suffix)), Some((last, _))) =
                (first.split_once('.'), last.split_once('.'))
            {
                if let (Ok(start), Ok(stop)) = (first.parse::<u8>(), last.parse::<u8>()) {
                    let count = (stop + 32 - start) % 32 + 1;
                    if count <= 4 {
                        let list = (0..count)
                            .map(|k| format!("z{}.{suffix}", (start + k) % 32))
                            .collect::<Vec<_>>()
                            .join(", ");
                        r.args = format!("{{{list}}}{tail}");
                    }
                }
            }
        }
    }
    if matches!(op, "ORRXri" | "ORRWri") && w >> 5 & 31 == 31 {
        if let Some(a64::Operand {
            value: a64::OperandValue::Immediate(v),
            ..
        }) = i.operands.last()
        {
            let val = if op == "ORRWri" {
                i64::from(*v as i32)
            } else {
                *v
            };
            if d.op_count == 3 {
                drop_op(d, 1);
            }
            d.operands[1].__bindgen_anon_1.imm = val;
            d.operands[1].access = 0;
            r.mnemonic = "mov".into();
            r.id = A64.id("mov").unwrap();
            if let Some((dst, _)) = r.args.split_once(',') {
                r.args = format!(
                    "{dst}, #{}{}",
                    if val < 0 { "-" } else { "" },
                    uint(val.unsigned_abs())
                );
            }
        }
    }
    if op == "MSR" && i.encoding_name() != "MSR" {
        let key = w >> 5 & 65535;
        let rt = w & 31;
        let name = if rt == 31 {
            "xzr".into()
        } else {
            format!("x{rt}")
        };
        r.id = A64.id("msr").unwrap();
        r.mnemonic = "msr".into();
        r.args = format!(
            "s{}_{}_c{}_c{}_{}, {name}",
            key >> 14,
            key >> 11 & 7,
            key >> 7 & 15,
            key >> 3 & 15,
            key & 7
        );
        d.op_count = 2;
        d.operands[0] = raw_op(ARM64_OP_REG_MRS, key);
        d.operands[1] = raw_op(ARM64_OP_REG, A64.reg(Some(&name)));
    }
    if op == "MSRpstatesvcrImm1" {
        d.op_count = 2;
        d.operands[0] = raw_op(ARM64_OP_SVCR, 0xda12);
        d.operands[0].svcr = w >> 9 & 7;
        d.operands[1] = raw_op(ARM64_OP_IMM, w >> 8 & 1);
    }
}

fn uint(v: u64) -> String {
    if v < 10 {
        v.to_string()
    } else {
        format!("{v:#x}")
    }
}
fn unsigned_operands(args: &str) -> String {
    args.split(", ")
        .map(|arg| {
            let Some(s) = arg.strip_prefix("#-") else {
                return arg.to_owned();
            };
            let value = if let Some(h) = s.strip_prefix("0x") {
                u64::from_str_radix(h, 16)
            } else {
                s.parse::<u64>()
            };
            value.map_or_else(
                |_| arg.to_owned(),
                |v| format!("#{}", uint(v.wrapping_neg())),
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The release selects SYS aliases with its own AT, DC, IC and TLBI tables.
pub(super) fn system(index: u16, w: u32, load: bool) -> Option<Record> {
    let key = (w >> 5 & 0x3fff) as u16;
    let rt = w & 31;
    let register = if rt == 31 {
        "xzr".to_owned()
    } else {
        format!("x{rt}")
    };
    let alias = (!load)
        .then(|| metadata::SYS.binary_search_by_key(&key, |a| a.0).ok())
        .flatten()
        .map(|n| metadata::SYS[n]);
    let (mnemonic, mut args, needs_reg) = match alias {
        Some((_, m, name, needs)) => (m, name.to_owned(), needs),
        None => {
            let fields = format!(
                "#{}, c{}, c{}, #{}",
                key >> 11,
                key >> 7 & 15,
                key >> 3 & 15,
                key & 7
            );
            if load {
                ("sysl", format!("{register}, {fields}"), false)
            } else {
                ("sys", fields, rt != 31)
            }
        }
    };
    if needs_reg {
        args.push_str(", ");
        args.push_str(&register);
    }
    let mut r = Record::new(A64.id(mnemonic)?, 4, mnemonic, args);
    r.raw = Some(index);
    let d = unsafe { &mut r.detail.__bindgen_anon_1.arm64 };
    if let Some((_, _, name, _)) = alias {
        d.operands[0] = raw_op(ARM64_OP_SYS, sysops::public_value(name));
        d.op_count = 1;
    } else {
        if load {
            d.operands[0] = raw_op(ARM64_OP_REG, A64.reg(Some(&register)));
        }
        for (i, (kind, v)) in [
            (ARM64_OP_IMM, key >> 11),
            (ARM64_OP_CIMM, key >> 7 & 15),
            (ARM64_OP_CIMM, key >> 3 & 15),
            (ARM64_OP_IMM, key & 7),
        ]
        .into_iter()
        .enumerate()
        {
            d.operands[i + usize::from(load)] = raw_op(kind, u32::from(v));
        }
        d.op_count = 4 + u8::from(load);
    }
    if needs_reg {
        d.operands[usize::from(d.op_count)] = raw_op(ARM64_OP_REG, A64.reg(Some(&register)));
        d.op_count += 1;
    }
    Some(r)
}
