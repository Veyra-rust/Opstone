//! Stable ARM writer aliases and operand conventions shared by C detail and text.
use super::{arm_op_mem, cs_arm_op, Record, ARM, ARM_OP_IMM, ARM_OP_MEM, ARM_OP_REG};

fn word(mode: u32, bytes: &[u8]) -> Option<u32> {
    let raw = *bytes.first_chunk::<4>()?;
    let big = mode >> 31 != 0;
    if mode & 16 == 0 || big {
        return Some(if big {
            u32::from_be_bytes(raw)
        } else {
            u32::from_le_bytes(raw)
        });
    }
    Some(u32::from_le_bytes(raw).rotate_left(16))
}

fn immediate(v: i32) -> String {
    if v.unsigned_abs() <= 9 {
        format!("#{v}")
    } else if v < 0 {
        format!("#-0x{:x}", v.unsigned_abs())
    } else {
        format!("#{v:#x}")
    }
}

fn operand(kind: u32, access: u8) -> cs_arm_op {
    cs_arm_op {
        type_: kind,
        access,
        vector_index: -1,
        neon_lane: -1,
        // The C operand contains integer fields, booleans and a numeric union.
        ..unsafe { std::mem::zeroed() }
    }
}

pub(super) fn prepare(r: &mut Record, mode: u32, bytes: &[u8], unsigned: bool) {
    let arm = unsafe { &mut r.detail.__bindgen_anon_1.arm };
    if arm.cps_mode != 0 && arm.cps_flag == 0 && r.args.starts_with("none") {
        arm.cps_flag = 16;
    }
    let Some(w) = word(mode, bytes).filter(|_| r.size == 4) else {
        return;
    };
    let thumb = mode & 16 != 0;
    if thumb && w == 0xf3de8f00 {
        // The printed ERET alias retains t2SUBS_PC_LR's public SUBS ID.
        r.id = ARM.id("subs").unwrap();
    }
    if thumb && w & 0xffff_f000 == 0xf83f_f000 && r.mnemonic.starts_with("pldw") {
        r.mnemonic = r.mnemonic.replacen("pldw", "pld", 1);
        r.id = ARM.id("pld").unwrap();
    }
    let arm = unsafe { &mut r.detail.__bindgen_anon_1.arm };
    let pc = ARM.reg(Some("pc"));
    if matches!(r.mnemonic.as_str(), "ssbb" | "pssbb") {
        r.mnemonic = "dsb".into();
        r.args = immediate((w & 15) as i32);
        arm.mem_barrier = (w & 15) + 1;
    } else if r.mnemonic == "isb" && r.args.starts_with('#') {
        r.args = format!("#{:#x}", w & 15);
    } else if thumb && w & 0xffff_0fff == 0xf85d_0b04 && r.mnemonic.starts_with("pop") {
        // Thumb's single-register LDR post-indexed uses its underlying mnemonic.
        let register = r.args.trim_matches(['{', '}']);
        r.args = format!("{register}, [sp], #4");
        r.mnemonic = r.mnemonic.replacen("pop", "ldr", 1);
        r.id = ARM.id("ldr").unwrap();
        arm.op_count = 3;
        arm.operands[1] = operand(ARM_OP_MEM, 0);
        arm.operands[1].__bindgen_anon_1.mem = arm_op_mem {
            base: ARM.reg(Some("sp")),
            scale: 1,
            disp: 0,
            index: 0,
            lshift: 0,
        };
        arm.operands[2] = operand(ARM_OP_IMM, 0);
        arm.operands[2].__bindgen_anon_1.imm = 4;
    } else if thumb && w & 0xfbff_8000 == 0xf2af_0000 && r.mnemonic.starts_with("adr") {
        // The stable SUBW writer retains PC as an explicit source register.
        let v = (w & 255) | ((w >> 4) & 0x700) | ((w >> 15) & 0x800);
        if let Some((dest, _)) = r.args.split_once(", ") {
            r.args = format!("{dest}, pc, {}", immediate(v as i32));
            r.mnemonic = r.mnemonic.trim_end_matches(".w").replacen("adr", "subw", 1);
            arm.op_count = 3;
            arm.operands[2] = operand(ARM_OP_IMM, 0);
            arm.operands[2].__bindgen_anon_1.imm = v as i32;
            arm.operands[1] = operand(ARM_OP_REG, 1);
            arm.operands[1].__bindgen_anon_1.reg = pc as i32;
        }
    } else if thumb && w & 0xffff_ff00 == 0xf3de_8f00 && arm.op_count == 3 {
        // PC and LR are fixed text in the exception-return instruction template.
        arm.operands[0] = arm.operands[2];
        arm.op_count = 1;
    }
    let ops = &arm.operands[..usize::from(arm.op_count)];
    if let Some(last) = ops.last().filter(|op| op.type_ == ARM_OP_IMM) {
        let v = unsafe { last.__bindgen_anon_1.imm };
        let a32_modified = !thumb && w & 0x0e00_0000 == 0x0200_0000 && w >> 28 != 15;
        let thumb_modified = thumb && w & 0xfa00_8000 == 0xf000_0000;
        if let Some((prefix, _)) = r.args.rsplit_once(", #") {
            if v < 0 && (a32_modified || thumb_modified) {
                let logical = ARM
                    .lookup('i', r.id)
                    .and_then(|s| s.to_str().ok())
                    .is_some_and(|n| matches!(n, "and" | "orr" | "eor" | "bic" | "mvn"));
                let imm = if a32_modified || logical || unsigned {
                    format!("#{:#x}", v as u32)
                } else {
                    immediate(v)
                };
                r.args = format!("{prefix}, {imm}");
            } else if r.mnemonic.starts_with("vcvt") && v > 9 {
                r.args = format!("{prefix}, {}", immediate(v));
            }
        }
    }
    let extra = !thumb && w & 0x0e00_0090 == 0x90 && w & 0x60 != 0;
    let a32_single = !thumb && w & 0x0c00_0000 == 0x0400_0000;
    for op in arm
        .operands
        .iter_mut()
        .take(usize::from(arm.op_count))
        .filter(|o| o.type_ == ARM_OP_MEM)
    {
        let mem = unsafe { &mut op.__bindgen_anon_1.mem };
        let scalar = r.mnemonic.starts_with("ldr")
            || r.mnemonic.starts_with("str")
            || r.mnemonic.starts_with("pl");
        if !thumb && r.mnemonic.starts_with("pli") && mem.index == 0 && w & 0x0280_0fff == 0 {
            r.args = r.args.replace(", #0]", ", #-0]");
        }
        if thumb
            && scalar
            && mem.base == pc
            && mem.index == 0
            && w & (1 << 23) != 0
            && w & 0xfff == 0
        {
            r.args = r.args.replace("[pc]", "[pc, #0]");
        }
        if r.mnemonic.starts_with("rfe") {
            let base = mem.base;
            op.type_ = ARM_OP_REG;
            op.__bindgen_anon_1.reg = base as i32;
            continue;
        }
        if a32_single
            || extra && mem.index == 0
            || r.mnemonic.starts_with("ldc")
            || r.mnemonic.starts_with("stc")
            || matches!(r.mnemonic.as_str(), "vldr" | "vstr")
        {
            mem.scale = 1;
        }
        let pre = w & (1 << 24) != 0;
        if extra && pre && w & (1 << 23) == 0 && mem.index == 0 {
            op.subtracted = true;
        }
        if a32_single && pre && w & (1 << 23) == 0 && mem.disp == 0 && w & 0x0200_0fff == 0 {
            r.args = r.args.replace(", #0]", ", #-0]");
        }
        if thumb && scalar && mem.index == 0 {
            let neg_zero = if w & 0xfe00_0000 == 0xe800_0000 || mem.base == pc {
                w & (1 << 23) == 0
            } else {
                w & 0x0000_0800 != 0 && w & 0x0200 == 0 && w & (1 << 23) == 0
            };
            let n = mem.disp;
            if n < 0 || n == 0 && neg_zero {
                let old = format!(", {}]", immediate(n));
                r.args = r
                    .args
                    .replace(&old, &format!(", #-0x{:x}]", n.unsigned_abs()));
            }
        }
    }
}

pub(super) fn finish(r: &mut Record, mode: u32, bytes: &[u8]) {
    let Some(w) = word(mode, bytes).filter(|_| r.size == 4) else {
        return;
    };
    let thumb = mode & 16 != 0;
    let name = ARM
        .lookup('i', r.id)
        .and_then(|s| s.to_str().ok())
        .unwrap_or("");
    if name.starts_with("rfe") && r.args.starts_with('#') {
        let d = unsafe { &mut r.detail.__bindgen_anon_1.arm };
        d.operands[0] = operand(ARM_OP_IMM, 0);
        d.operands[0].__bindgen_anon_1.imm = [3, 1, 4, 2][(w as usize >> 23) & 3];
    }
    if matches!(name, "vsdot" | "vudot" | "vcadd" | "vcmla") {
        let d = unsafe { &mut r.detail.__bindgen_anon_1.arm };
        d.vector_data = 0;
        if let Some((prefix, n)) = r.args.rsplit_once(", #") {
            if let Ok(n) = n.parse::<i32>() {
                r.args = format!("{prefix}, {}", immediate(n));
            }
        }
    }
    if !thumb
        && matches!(name, "asr" | "lsr" | "lsl" | "ror" | "rrx")
        && w & 0x0fef_0000 == 0x01a0_0000
    {
        r.group(147);
        let d = unsafe { &mut r.detail.__bindgen_anon_1.arm };
        if d.op_count == 3 && d.operands[2].type_ == ARM_OP_REG {
            d.operands[1].shift.type_ = 0;
            d.operands[1].shift.value = 0;
        }
        if d.op_count == 3 && d.operands[2].type_ == ARM_OP_IMM {
            let v = unsafe { d.operands[2].__bindgen_anon_1.imm };
            d.operands[1].shift.type_ = match name {
                "asr" => 1,
                "lsl" => 2,
                "lsr" => 3,
                "ror" => 4,
                _ => 5,
            };
            d.operands[1].shift.value = v as u32;
            d.op_count = 2;
            if let Some((prefix, _)) = r.args.rsplit_once(", #") {
                r.args = format!("{prefix}, {}", immediate(v));
            }
        }
    }
    if !thumb && w & 0xfe00_0000 == 0xfa00_0000 && name == "blx" {
        for g in [7, 147, 138, 1] {
            r.group(g);
        }
    }
    if thumb
        && w & 0xfe0f_0000 == 0xf80f_0000
        && matches!(name, "ldr" | "ldrb" | "ldrh" | "ldrsb" | "ldrsh" | "pld")
    {
        r.detail.groups_count = 0;
        r.group(152);
    }
    let d = unsafe { &mut r.detail.__bindgen_anon_1.arm };
    if thumb
        && matches!(name, "ldr" | "ldrb" | "ldrh" | "ldrsb" | "ldrsh")
        && w & 0xfe0f_0000 == 0xf80f_0000
    {
        d.writeback = false;
        d.post_index = false;
        r.detail.writeback = false;
    }
    if thumb && w & 0xffff_ff00 == 0xf3de_8f00 && d.op_count == 1 {
        d.operands[0].access = 0;
    }
    if matches!(name, "ldrht" | "ldrsht" | "ldrsbt" | "strht") && d.op_count >= 3 {
        d.operands[usize::from(d.op_count) - 1].subtracted = false;
    }
    if name.starts_with("aes") || name.starts_with("sha") {
        d.vector_size = 0;
    }
    if name == "vcvt" {
        if let Some((prefix, v)) = r.args.rsplit_once(", #").and_then(|(p, n)| {
            n.parse::<u32>()
                .ok()
                .filter(|n| *n > i32::MAX as u32)
                .map(|v| (p, v))
        }) {
            r.args = format!("{prefix}, #{v:#x}");
        }
    }
    if matches!(name, "vmovx" | "vins") {
        d.vector_data = 0;
    }
    if name == "tbh" && d.op_count == 1 {
        d.operands[0].__bindgen_anon_1.mem.lshift = 1;
    }
    if !thumb && w & 0x0fff_ffff == 0x01a0_f00e && d.op_count == 2 {
        d.operands[0].access = 2;
        d.operands[1].access = 1;
    }
    if matches!(name, "vcmp" | "vcmpe") {
        d.update_flags = false;
    }
    if name == "uadd8" {
        d.update_flags = true;
    }
    if d.cps_mode != 0 && d.cps_flag == 0 && r.args.starts_with("none") {
        d.cps_flag = 16;
    }
    if !thumb && matches!(name, "ldrexd" | "ldaexd" | "strexd" | "stlexd") {
        let load = name.starts_with("ld");
        let i = usize::from(!load);
        if usize::from(d.op_count) == i + 3 {
            d.operands[i].access = 0;
            d.operands[i + 1].access = 0;
            d.operands[i + 2].access = if load { 2 } else { 1 };
        }
    }
}

// An unknown M-class selector returns SoftFail without appending its MC
// operand. In the released writer the remaining operands shift one position.
pub(super) fn soft_thumb_mask(r: &mut Record, write: bool) {
    let d = unsafe { &mut r.detail.__bindgen_anon_1.arm };
    let pred = d.cc.saturating_sub(1);
    let selector = if write {
        unsafe { d.operands[1].__bindgen_anon_1.reg as u8 }
    } else {
        pred as u8
    };
    let mut text = String::new();
    let mut n = 0;
    if !write {
        text.push_str(r.args.split_once(", ").map_or(&*r.args, |v| v.0));
        text.push_str(", ");
        n = 1;
    }
    if let Some(name) = super::arm_sysregs::mclass_name(selector) {
        text.push_str(name);
        d.operands[n] = operand(super::ARM_OP_SYSREG, 0);
        d.operands[n].__bindgen_anon_1.reg = super::arm_sysregs::named_register(name).unwrap();
        n += 1;
    } else {
        use std::fmt::Write;
        write!(text, "{selector:x}").unwrap();
    }
    if write {
        text.push_str(", ");
        text.push_str(&immediate(pred as i32));
        d.operands[n] = operand(ARM_OP_IMM, 0);
        d.operands[n].__bindgen_anon_1.imm = pred as i32;
        n += 1;
    }
    d.op_count = n as u8;
    d.cc = if pred == 14 { 1 } else { 4 };
    r.mnemonic = format!(
        "{}{}",
        if write { "msr" } else { "mrs" },
        if pred == 14 { "eq" } else { "lo" }
    );
    r.args = text;
}

// A soft-failed M-class mask emits no MC operand. Its source and predicate
// then occupy the mask and source positions in the 5.0.9 writer.
pub(super) fn status_write(bytes: &[u8], mode: u32, syntax: usize) -> Option<Record> {
    if mode & 16 != 0 {
        return None;
    }
    let w = word(mode, bytes)?;
    let mask = (((w >> 18) & 16) | ((w >> 16) & 15)) as u8;
    let mclass = mode & 32 != 0;
    if !mclass && mask != 16 {
        return None;
    }
    let register_form = w & 0x0fb0_fff0 == 0x0120_f000;
    if w >> 28 == 15 || (!register_form && w & 0x0fb0_f000 != 0x0320_f000) {
        return None;
    }
    let id = ARM.id("msr")?;
    super::arm_encoding::lookup(mode, bytes, 4, id)?;
    let cc = w >> 28;
    let rm = (w & 15) as usize;
    let register = [
        66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 12, 10, 11,
    ][rm];
    let raw = if register_form { register } else { w & 0xfff };
    let known = !mclass || super::arm_sysregs::mclass_name(mask).is_some();
    let selector = if known { mask } else { raw as u8 };
    let printed_cc = if known {
        cc
    } else if cc == 14 {
        0
    } else {
        3
    };
    let suffix = [
        "eq", "ne", "hs", "lo", "mi", "pl", "vs", "vc", "hi", "ls", "ge", "lt", "gt", "le", "",
    ][printed_cc as usize];
    let mut r = Record::new(id, 4, &format!("msr{suffix}"), String::new());
    let d = unsafe { &mut r.detail.__bindgen_anon_1.arm };
    d.cc = printed_cc + 1;
    if !mclass {
        r.args.push_str("spsr");
    } else if let Some(name) = super::arm_sysregs::mclass_name(selector) {
        r.args.push_str(name);
        d.operands[0] = operand(super::ARM_OP_SYSREG, 0);
        d.operands[0].__bindgen_anon_1.reg = super::arm_sysregs::named_register(name)?;
        d.op_count = 1;
    } else {
        r.args = format!("{selector:x}");
    }
    r.args.push_str(", ");
    let n = usize::from(d.op_count);
    if known && register_form {
        let name = if syntax == 3 && (9..=12).contains(&rm) {
            format!("r{rm}")
        } else {
            ARM.lookup('r', register)?.to_str().ok()?.to_owned()
        };
        r.args.push_str(&name);
        d.operands[n] = operand(ARM_OP_REG, 1);
        d.operands[n].__bindgen_anon_1.reg = register as i32;
        d.op_count += 1;
    } else {
        let encoded = if known { raw } else { cc };
        let rotation = (encoded >> 7) & 30;
        let bits = encoded & 255;
        let value = bits.rotate_right(rotation);
        if (0..rotation).step_by(2).any(|s| value.rotate_left(s) < 256) {
            r.args.push_str(&format!("#{bits}, #{rotation}"));
            for (j, v) in [bits, rotation].into_iter().enumerate() {
                d.operands[n + j] = operand(ARM_OP_IMM, 0);
                d.operands[n + j].__bindgen_anon_1.imm = v as i32;
            }
            d.op_count += 2;
        } else {
            r.args.push_str(&if value <= 9 {
                format!("#{value}")
            } else {
                format!("#{value:#x}")
            });
            d.operands[n] = operand(ARM_OP_IMM, 0);
            d.operands[n].__bindgen_anon_1.imm = value as i32;
            d.op_count += 1;
        }
    }
    Some(r)
}
