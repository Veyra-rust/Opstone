//! Translate native AArch64 data into the stable 5.0.9 public record.
use super::*;
#[path = "aarch64_stable/metadata.rs"]
mod metadata;
#[path = "aarch64_stable/release.rs"]
mod release;
#[path = "arm64_sysops.rs"]
mod sysops;
const SIGNED_IMM: u8 = 1;
const IMM8_SHIFT: u8 = 2;
const ROTATION: u8 = 4;
const EXACT_FLOAT: u8 = 8;
const SVE_REGISTER: u8 = 16;

pub(super) fn encoding(index: u16) -> Option<&'static EncodingMeta> {
    let row = metadata::INDICES[usize::from(index)];
    (row != 0).then(|| &metadata::ROWS[usize::from(row)])
}
pub(super) fn decode(bytes: &[u8], pc: u64, endian: Endian, unsigned: bool) -> Option<Record> {
    let data = *bytes.first_chunk::<4>()?;
    let word = if endian == Endian::Big {
        u32::from_be_bytes(data)
    } else {
        u32::from_le_bytes(data)
    };
    let (stable_id, stable) = a64::capstone5_encoding(word)?;
    // The release's pair-transfer switch has no transfer class for STGP.
    if matches!(stable, "STGPi" | "STGPpre" | "STGPpost")
        || matches!(
            stable,
            "ADDWri"
                | "ADDSWri"
                | "SUBWri"
                | "SUBSWri"
                | "ADDXri"
                | "ADDSXri"
                | "SUBXri"
                | "SUBSXri"
        ) && word & (1 << 23) != 0
    {
        return None;
    }
    if matches!(stable, "SYSxt" | "SYSLxt") {
        return release::system(stable_id, word, stable == "SYSLxt");
    }
    let ordinary_prefetch = matches!(
        stable,
        "PRFMroX" | "PRFMroW" | "PRFMui" | "PRFMl" | "PRFUMi"
    );
    // Resolved below using the stable prefetch/hint names. Later revisions assign new aliases.
    let adjusted = if ordinary_prefetch {
        word & !31
    } else if stable == "HINT" && word >> 5 & 127 == 40 {
        word & !(127 << 5) | 6 << 5
    } else {
        word
    };
    let data = match endian {
        Endian::Little => adjusted.to_le_bytes(),
        Endian::Big => adjusted.to_be_bytes(),
    };
    // The stable pair-offset, logical-immediate and move-wide printers choose
    // their own sign convention independently of CS_OPT_UNSIGNED.
    let recipe = metadata::PRINT[usize::from(stable_id)];
    let signed_printer = recipe & (SIGNED_IMM | IMM8_SHIFT) != 0
        || matches!(stable, "ADDVL_XXI" | "ADDPL_XXI" | "RDVLI_XI")
        || (recipe & SVE_REGISTER != 0 && (stable.contains("ZI") || stable.starts_with("INDEX_")))
        || (stable.ends_with("post") && (stable.starts_with("LDR") || stable.starts_with("STR")))
        || word & 0x3a00_0000 == 0x2800_0000
        || matches!(word & 0x1f80_0000, 0x1200_0000 | 0x1280_0000);
    let i = a64::AArch64 {
        endian,
        unsigned_immediates: unsigned && !signed_printer,
        ..Default::default()
    }
    .decode_one(&data, pc)
    .ok()?;
    if i.soft_fail && !matches!(stable, "STGPreIndex" | "STGPostIndex") {
        return None;
    }
    let m = i.mnemonic();
    let stem = m.split('.').next()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let args = args
        .to_ascii_lowercase()
        .replace("{ ", "{")
        .replace(" }", "}");
    let id = if m == "bfc" {
        A64.id("bfm")
    } else if m == "mov" && i.encoding_name().starts_with("DUP") && !stable.contains("_Z") {
        A64.id("dup")
    } else if m == "movz" {
        A64.id("mov")
    } else {
        A64.id(m).or_else(|| A64.id(stem))
    }?;
    let mut r = Record::new(id, 4, m, args);
    r.raw = Some(stable_id);
    let reg = |x: a64::Register| A64.reg(x.name());
    r.reads = regset(&i.registers_read, reg);
    r.writes = regset(&i.registers_written, reg);
    let d = unsafe { &mut r.detail.__bindgen_anon_1.arm64 };
    d.cc = i.condition.map_or(0, |c| u32::from(c) + 1);
    d.update_flags = i.updates_flags;
    let has_memory = i
        .operands
        .iter()
        .any(|o| matches!(o.value, a64::OperandValue::Memory(_)));
    d.post_index = has_memory
        && r.args
            .rsplit_once("], ")
            .is_some_and(|(_, tail)| !tail.starts_with('['));
    d.writeback = d.post_index || r.args.contains("]!");
    // The 5.0.9 ARM64 printer sets the architecture-specific flag only.
    for (op, dst) in i.operands.iter().zip(&mut d.operands) {
        d.op_count += 1;
        dst.vector_index = op.lane.unwrap_or(-1);
        dst.vas = match (op.arrangement >> 8, op.arrangement & 255) {
            (16, 8) => 1,
            (8, 8) => 2,
            (4, 8) => 3,
            (0 | 1, 8) => 4,
            (8, 16) => 5,
            (4, 16) => 6,
            (2, 16) => 7,
            (0 | 1, 16) => 8,
            (4, 32) => 9,
            (2, 32) => 10,
            (0 | 1, 32) => 11,
            (2, 64) => 12,
            (0 | 1, 64) => 13,
            (0 | 1, 128) => 14,
            _ => 0,
        };
        dst.access = op.access.0;
        if let Some((kind, value)) = op.shift {
            dst.shift.type_ = kind.into();
            dst.shift.value = value;
        }
        dst.ext = op.extender.unwrap_or(0).into();
        if !r.args.contains("uxt") && !r.args.contains("sxt") {
            dst.ext = 0;
        }
        if dst.ext != 0 && dst.shift.value == 0 && !matches!(op.value, a64::OperandValue::Memory(_))
        {
            dst.shift.type_ = 0;
        }
        match op.value {
            a64::OperandValue::Matrix {
                tile,
                slice,
                offset,
                ..
            } => {
                let t = if tile == a64::Register::ZA {
                    10
                } else {
                    279 + u32::from(tile.0.saturating_sub(a64::Register::ZAB0.0))
                };
                dst.vas = 0;
                if let Some(base) = slice {
                    dst.type_ = ARM64_OP_SME_INDEX;
                    dst.__bindgen_anon_1.sme_index = arm64_op_sme_index {
                        reg: t,
                        base: reg(base),
                        disp: i32::from(offset),
                    };
                } else {
                    dst.type_ = ARM64_OP_REG;
                    dst.__bindgen_anon_1.reg = t;
                }
            }
            a64::OperandValue::Predicate {
                reg: v,
                vector_select: Some(base),
                index,
            } => {
                dst.vas = 0;
                dst.type_ = ARM64_OP_SME_INDEX;
                dst.__bindgen_anon_1.sme_index = arm64_op_sme_index {
                    reg: reg(v),
                    base: reg(base),
                    disp: index,
                };
            }
            a64::OperandValue::Predicate { reg: v, .. } => {
                dst.type_ = ARM64_OP_REG;
                dst.__bindgen_anon_1.reg = reg(v);
                dst.vas = 0;
            }
            a64::OperandValue::Register(v) => {
                dst.type_ = ARM64_OP_REG;
                let name = v.name().unwrap_or("");
                if (name.starts_with('z') || name.starts_with('p')) && !op.list_member && m != "mov"
                {
                    dst.vas = 0;
                }
                dst.__bindgen_anon_1.reg = if op.vector_register
                    && name.len() > 1
                    && matches!(name.as_bytes()[0], b'd' | b'q' | b's' | b'h' | b'b')
                {
                    A64.reg(Some(&format!("v{}", &name[1..])))
                } else {
                    reg(v)
                };
            }
            a64::OperandValue::Immediate(v) => {
                dst.type_ = ARM64_OP_IMM;
                dst.__bindgen_anon_1.imm = v;
            }
            a64::OperandValue::CImmediate(v) => {
                dst.type_ = ARM64_OP_CIMM;
                dst.__bindgen_anon_1.imm = v;
            }
            a64::OperandValue::FloatingPoint(v) => {
                dst.type_ = ARM64_OP_FP;
                dst.__bindgen_anon_1.fp = v;
            }
            a64::OperandValue::Memory(v) => {
                dst.vas = 0;
                dst.type_ = ARM64_OP_MEM;
                if v.base.is_none() && v.index.is_none() {
                    dst.type_ = ARM64_OP_IMM;
                    dst.__bindgen_anon_1.imm = v.displacement;
                    continue;
                }
                dst.__bindgen_anon_1.mem = arm64_op_mem {
                    base: v.base.map_or(0, reg),
                    index: v.index.map_or(0, reg),
                    disp: v.displacement as i32,
                };
            }
            a64::OperandValue::System { subtype, value, .. } => {
                dst.type_ = match subtype {
                    17 | 18 => {
                        let key = value as u16;
                        let mask = if subtype == 17 { 1 } else { 2 };
                        let name = if key == 0x9828 {
                            Some(if subtype == 17 {
                                "dbgdtrrx_el0"
                            } else {
                                "dbgdtrtx_el0"
                            })
                        } else if key == 0xe100 {
                            Some("ttbr0_el2")
                        } else {
                            sysregs::REGISTERS
                                .binary_search_by_key(&key, |p| p.0)
                                .ok()
                                .and_then(|k| {
                                    let (_, name, flags) = sysregs::REGISTERS[k];
                                    (flags & mask != 0).then_some(name)
                                })
                        };
                        let generic;
                        let spelling = if let Some(name) = name {
                            name
                        } else {
                            generic = format!(
                                "s{}_{}_c{}_c{}_{}",
                                key >> 14,
                                (key >> 11) & 7,
                                (key >> 7) & 15,
                                (key >> 3) & 15,
                                key & 7
                            );
                            &generic
                        };
                        if let Some((lhs, rhs)) = r.args.split_once(", ") {
                            r.args = if subtype == 17 {
                                format!("{lhs}, {spelling}")
                            } else {
                                format!("{spelling}, {rhs}")
                            };
                        }
                        if name.is_some() {
                            ARM64_OP_SYS
                        } else {
                            ARM64_OP_REG_MRS
                        }
                    }
                    29 | 30 => ARM64_OP_PSTATE,
                    22 | 24 | 25 => ARM64_OP_BARRIER,
                    26 | 27 => ARM64_OP_PREFETCH,
                    20 => ARM64_OP_SVCR,
                    _ => ARM64_OP_SYS,
                };
                dst.__bindgen_anon_1.sys = value as u32;
            }
            _ => {}
        }
    }
    if matches!(stem, "at" | "dc" | "ic" | "tlbi") && d.op_count > 0 {
        d.operands[0].__bindgen_anon_1.sys = sysops::public_value(r.args.split(',').next()?);
    }
    if r.args.starts_with('{') && r.args.contains("}[") {
        let n = i.operands.iter().take_while(|o| o.list_member).count();
        for op in d.operands.iter_mut().take(n.saturating_sub(1)) {
            op.vector_index = -1;
        }
    }
    if matches!(
        stem,
        "bfxil" | "bfi" | "bfc" | "ubfx" | "sbfx" | "sbfiz" | "ubfiz" | "lsr" | "lsl" | "asr"
    ) {
        r.args = r
            .args
            .split(", ")
            .map(
                |s| match s.strip_prefix('#').and_then(|s| s.parse::<u64>().ok()) {
                    Some(v) if v > 9 => format!("#0x{v:x}"),
                    _ => s.to_owned(),
                },
            )
            .collect::<Vec<_>>()
            .join(", ");
    }
    if matches!(stem, "adr" | "adrp")
        || (matches!(stem, "ldr" | "ldrsw" | "prfm") && !r.args.contains('['))
    {
        add_hash_to_target(&mut r.args);
    }
    if matches!(stem, "prfm" | "prfum")
        && d.op_count > 0
        && d.operands[0].type_ == ARM64_OP_PREFETCH
    {
        d.operands.copy_within(1..usize::from(d.op_count), 0);
        d.op_count -= 1;
    }
    if matches!(stem, "shll" | "shll2") && d.op_count == 2 {
        let op = &mut d.operands[2];
        op.vector_index = -1;
        op.type_ = ARM64_OP_IMM;
        op.__bindgen_anon_1.imm = 8 << ((i.word >> 22) & 3);
        d.op_count = 3;
    }
    if matches!(stem, "lsr" | "lsl" | "asr" | "ror") && d.op_count == 2 && !r.args.contains('#') {
        let rm = (i.word >> 16) & 31;
        let prefix = if i.word >> 31 == 1 { "x" } else { "w" };
        let name = if rm == 31 {
            format!("{prefix}zr")
        } else {
            format!("{prefix}{rm}")
        };
        let op = &mut d.operands[2];
        op.type_ = ARM64_OP_REG;
        op.vector_index = -1;
        op.__bindgen_anon_1.reg = A64.reg(Some(&name));
        d.op_count = 3;
    }
    if matches!(stem, "lsr" | "lsl" | "asr" | "ror") {
        d.operands[1].shift.type_ = 0;
        d.operands[1].shift.value = 0;
    }
    if matches!(stem, "movi" | "mvni" | "bic" | "orr")
        && !r.args.contains("lsl")
        && !r.args.contains("msl")
    {
        for op in &mut d.operands[..usize::from(d.op_count)] {
            if op.shift.value == 0 && op.shift.type_ <= 1 {
                op.shift.type_ = 0;
            }
        }
    }
    if matches!(stem, "cmeq" | "cmge" | "cmgt" | "cmle" | "cmlt")
        && i.word >> 28 & 5 == 5
        && r.args.ends_with(", #0")
        && d.op_count == 3
    {
        // Both the stable scalar writer and its post-printer append the implicit zero.
        d.operands[3] = d.operands[2];
        d.op_count = 4;
    }
    if matches!(stem, "sys" | "sysl") {
        r.args = r
            .args
            .split(", ")
            .map(|s| {
                s.strip_prefix("c0x")
                    .and_then(|d| u8::from_str_radix(d, 16).ok())
                    .map_or_else(|| s.to_owned(), |v| format!("c{v}"))
            })
            .collect::<Vec<_>>()
            .join(", ");
    }
    if stem == "ands" || (stem == "tst" && stable == "ANDSXri") {
        if let Some(a64::Operand {
            value: a64::OperandValue::Immediate(v),
            ..
        }) = i.operands.last()
        {
            if *v < 0 {
                if let Some((before, _)) = r.args.rsplit_once(", #") {
                    let magnitude = v.unsigned_abs();
                    r.args = if magnitude < 10 {
                        format!("{before}, #-{magnitude}")
                    } else {
                        format!("{before}, #-0x{magnitude:x}")
                    };
                }
            }
        }
    }
    if stem == "fmov" && i.operands.iter().any(|o| o.lane.is_some()) {
        for op in d.operands.iter_mut().take(usize::from(d.op_count)) {
            op.vas = 0;
        }
    }
    if matches!(stem, "lsr" | "asr" | "lsl") && d.op_count == 2 && r.args.contains(", #") {
        let width = if i.word >> 31 != 0 { 64 } else { 32 };
        let immr = (i.word >> 16) & (width - 1);
        let op = &mut d.operands[2];
        op.type_ = ARM64_OP_IMM;
        op.vector_index = -1;
        op.__bindgen_anon_1.imm = i64::from(if stem == "lsl" {
            (width - immr) % width
        } else {
            immr
        });
        d.op_count = 3;
    }
    if r.args.ends_with("#0.0") && d.op_count != 0 {
        let last = &mut d.operands[usize::from(d.op_count) - 1];
        last.type_ = ARM64_OP_FP;
        last.__bindgen_anon_1.fp = 0.0;
    }
    if matches!(stem, "dsb" | "dmb" | "isb") && r.args.starts_with('#') && d.op_count == 1 {
        d.operands[0].type_ = ARM64_OP_IMM;
    }
    if d.post_index && usize::from(d.op_count) < d.operands.len() && d.op_count > 0 {
        let last = usize::from(d.op_count) - 1;
        if d.operands[last].type_ == ARM64_OP_MEM {
            let mut mem = unsafe { d.operands[last].__bindgen_anon_1.mem };
            let offset = &mut d.operands[last + 1];
            offset.vector_index = -1;
            if mem.index == 0 {
                offset.type_ = ARM64_OP_IMM;
                offset.__bindgen_anon_1.imm = i64::from(mem.disp);
            } else {
                offset.type_ = ARM64_OP_REG;
                offset.__bindgen_anon_1.reg = mem.index;
            }
            mem.disp = 0;
            mem.index = 0;
            d.operands[last].__bindgen_anon_1.mem = mem;
            d.op_count += 1;
        }
    }
    if r.args.starts_with('{')
        && d.post_index
        && stem != "ld1"
        && d.op_count > 0
        && d.operands[usize::from(d.op_count) - 1].type_ == ARM64_OP_IMM
    {
        d.op_count -= 1;
    }
    for op in &mut d.operands[..usize::from(d.op_count)] {
        if op.vector_index >= 0
            && op.vas == 13
            && (matches!(stem, "fmov" | "fmla" | "fmls" | "fmul" | "fmulx" | "dup")
                || (stem == "mov"
                    && i.encoding_name().starts_with("DUP")
                    && !stable.contains("_Z")))
        {
            op.vas = 0;
        }
    }
    match stem {
        "ret" | "retaa" | "retab" => r.group(3),
        "b" | "bc" | "cbnz" | "cbz" | "tbz" | "tbnz" => {
            add_hash_to_target(&mut r.args);
            r.group(1);
            r.group(7);
        }
        "bl" => {
            add_hash_to_target(&mut r.args);
            r.group(2);
            r.group(7);
            r.implicit(&[], &[A64.reg(Some("lr")) as u16]);
        }
        "br" => r.group(1),
        "blr" => r.group(2),
        "svc" => r.group(4),
        _ => {}
    }
    if matches!(stem, "mov" | "movk" | "movz" | "movn") {
        for dst in &mut unsafe { &mut r.detail.__bindgen_anon_1.arm64 }.operands {
            if dst.type_ == ARM64_OP_IMM {
                dst.access = 0;
            }
        }
    }
    release::finish(&mut r, &i, stable, word, recipe);
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_sysl_trace_and_invalid_pair_store() {
        let w = 0xd52b7739_u32;
        let insn = decode(&w.to_be_bytes(), 0, Endian::Big, true).unwrap();
        assert_eq!(
            (insn.mnemonic.as_str(), insn.args.as_str()),
            ("sysl", "x25, #3, c7, c7, #1")
        );
        assert!(decode(&[0; 3], 0, Endian::Little, false).is_none());
        assert!(decode(&0x69000000_u32.to_le_bytes(), 0, Endian::Little, false).is_none());
    }

    #[test]
    fn indexed_pair_stores_keep_generic_and_arm64_writeback_distinct() {
        for (word, post_index) in [(0x6d97_c1eb_u32, false), (0x6c9d_ceff, true)] {
            let record = decode(&word.to_be_bytes(), u64::MAX - 7, Endian::Big, false).unwrap();
            let arm64 = unsafe { record.detail.__bindgen_anon_1.arm64 };
            assert!(arm64.writeback);
            assert_eq!(arm64.post_index, post_index);
            assert!(!record.detail.writeback);
        }
    }

    #[test]
    fn small_negative_logical_masks_are_decimal() {
        let insn = decode(&0xf27efa63_u32.to_le_bytes(), 0, Endian::Little, false).unwrap();
        assert_eq!(insn.args, "x3, x19, #-3");
    }

    #[test]
    fn scalable_logical_masks_use_the_released_element_width() {
        let insn = decode(&0x05013799_u32.to_le_bytes(), 0, Endian::Little, false).unwrap();
        assert_eq!(insn.args, "z25.b, z25.b, #0x55555555");
        let d = unsafe { insn.detail.__bindgen_anon_1.arm64 };
        assert_eq!(d.operands[2].type_, ARM64_OP_IMM);
        assert_eq!(unsafe { d.operands[2].__bindgen_anon_1.imm }, 0x55555555);
    }
}
