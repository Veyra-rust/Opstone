//! Select stable per-encoding metadata after the safe native decoder has
//! successfully constructed an instruction. A matching public opcode guards
//! against feature and helper differences between the two releases.
use super::{EncodingMeta, Record, ARM};
#[path = "arm_encoding/data.rs"]
mod data;

fn uleb(bytes: &[u8], pos: &mut usize) -> Option<u32> {
    let mut value = 0;
    for shift in (0..32).step_by(7) {
        let b = *bytes.get(*pos)?;
        *pos += 1;
        value |= u32::from(b & 127) << shift;
        if b < 128 {
            return Some(value);
        }
    }
    None
}

fn select(
    table: &[u8],
    word: u32,
    profile: u8,
    public: u32,
) -> Option<(u16, u16, u8, &'static EncodingMeta)> {
    let mut pos = 0;
    let mut current = 0;
    let field = |start: u8, len: u8| (word >> start) & (u32::MAX >> (32 - u32::from(len)));
    while let Some(&op) = table.get(pos) {
        pos += 1;
        let matched = match op {
            1 => {
                let start = *table.get(pos)?;
                let len = *table.get(pos + 1)?;
                pos += 2;
                current = field(start, len);
                continue;
            }
            2 => current == uleb(table, &mut pos)?,
            3 => {
                let start = *table.get(pos)?;
                let len = *table.get(pos + 1)?;
                pos += 2;
                field(start, len) == uleb(table, &mut pos)?
            }
            4 => {
                let k = uleb(table, &mut pos)?;
                include_bytes!("arm_encoding/features.bin").get(k as usize)? & (1 << profile) != 0
            }
            5 | 6 => {
                let uid = uleb(table, &mut pos)?;
                uleb(table, &mut pos)?;
                let &(id, row, wb) = data::IDS.get(uid as usize)?;
                // Several stable backend IDs use underlying LLVM names. The
                // assembly alias and the numeric ID can differ in this release.
                let equivalent = matches!(
                    (id, public),
                    (106, 107 | 109)
                        | (251, 252 | 253 | 4)
                        | (2, 3)
                        | (63, 37 | 47 | 119 | 160 | 161 | 267 | 469 | 470 | 471)
                        | (52 | 53 | 56, 374)
                        | (58, 378)
                );
                if row != 0 && (public == u32::from(id) || equivalent) {
                    return Some((uid as u16, id, wb, data::RECORDS.get(row as usize)?));
                }
                if op == 5 {
                    return None;
                }
                false
            }
            7 => {
                uleb(table, &mut pos)?;
                uleb(table, &mut pos)?;
                continue;
            }
            _ => return None,
        };
        let &[a, b, c] = table.get(pos..)?.first_chunk::<3>()?;
        let skip = u32::from_le_bytes([a, b, c, 0]) as usize;
        pos += 3;
        if !matched {
            pos += skip;
        }
    }
    None
}

pub(super) fn lookup(
    mode: u32,
    bytes: &[u8],
    size: usize,
    public: u32,
) -> Option<(u16, u8, &'static EncodingMeta)> {
    lookup_row(mode, bytes, size, public).map(|(_, id, wb, meta)| (id, wb, meta))
}

pub(crate) fn writer_uid(mode: u32, bytes: &[u8], size: usize, public: u32) -> Option<u16> {
    lookup_row(mode, bytes, size, public).map(|row| row.0)
}

fn lookup_row(
    mode: u32,
    bytes: &[u8],
    size: usize,
    public: u32,
) -> Option<(u16, u16, u8, &'static EncodingMeta)> {
    let half = |b: &[u8]| {
        let v = *b.first_chunk::<2>()?;
        Some(u32::from(if mode >> 31 != 0 {
            u16::from_be_bytes(v)
        } else {
            u16::from_le_bytes(v)
        }))
    };
    let first = half(bytes)?;
    let profile = ((mode >> 4) & 7) as u8;
    let find = |table: &[u8], value| select(table, value, profile, public);
    macro_rules! candidate {
        ($table:literal,$word:expr) => {
            if let Some(row) = find(
                include_bytes!(concat!("arm_encoding/", $table, ".bin")),
                $word,
            ) {
                return Some(row);
            }
        };
    }
    if mode & 16 == 0 {
        let b = *bytes.first_chunk::<4>()?;
        let w = if mode >> 31 != 0 {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        };
        candidate!("ARM32", w);
        candidate!("VFP32", w);
        candidate!("VFPV832", w);
        candidate!("NEONData32", w);
        candidate!("NEONLoadStore32", w);
        candidate!("NEONDup32", w);
        candidate!("v8NEON32", w);
        candidate!("v8Crypto32", w);
        candidate!("CoProc32", w);
    } else if size == 2 {
        candidate!("Thumb16", first);
        candidate!("ThumbSBit16", first);
        candidate!("Thumb216", first);
    } else {
        let w = (first << 16) | half(bytes.get(2..)?)?;
        candidate!("Thumb32", w);
        candidate!("Thumb232", w);
        candidate!("VFP32", w);
        candidate!("VFPV832", w);
        candidate!("NEONDup32", w);
        let data = (w & 0xf0ff_ffff) | ((w & 0x1000_0000) >> 4) | 0x1200_0000;
        if (w >> 24) & 15 == 9 {
            candidate!("NEONLoadStore32", (w & 0xf0ff_ffff) | 0x0400_0000);
        }
        if (w >> 24) & 15 == 15 {
            candidate!("NEONData32", data);
        }
        candidate!("v8Crypto32", data);
        candidate!("v8NEON32", w & 0xf3ff_ffff);
        candidate!("Thumb2CoProc32", w);
    }
    None
}

pub(super) fn finish(r: &mut Record, mode: u32, bytes: &[u8]) {
    let name = ARM
        .lookup('i', r.id)
        .and_then(|n| n.to_str().ok())
        .unwrap_or("");
    if matches!(name, "push" | "pop" | "vpush" | "vpop") {
        let vector = name.starts_with('v');
        let loading = name.ends_with("pop");
        r.detail.regs_read_count = 0;
        r.detail.regs_write_count = 0;
        r.detail.groups_count = 0;
        if vector {
            r.group(144);
        } else {
            r.implicit(&[12], &[12]);
            if mode & 16 == 0 {
                r.group(147);
            } else if r.size == 2 {
                r.group(150);
                r.group(151);
            } else {
                r.group(152);
            }
        }
        let arm = unsafe { &mut r.detail.__bindgen_anon_1.arm };
        arm.writeback = false;
        arm.post_index = false;
        for op in arm.operands.iter_mut().take(usize::from(arm.op_count)) {
            op.access = if vector {
                3
            } else if loading {
                2
            } else {
                1
            };
        }
        return;
    }
    let Some((id, wb, EncodingMeta(read, write, groups, access))) = lookup(mode, bytes, r.size, r.id) else {
        return;
    };
    r.id = u32::from(id);
    r.detail.groups_count = 0;
    r.detail.regs_read_count = 0;
    r.detail.regs_write_count = 0;
    r.implicit(read, write);
    for &g in *groups {
        r.group(g);
    }
    let arm = unsafe { &mut r.detail.__bindgen_anon_1.arm };
    let bang = r.args.contains('!');
    arm.writeback = bang || wb & 1 != 0;
    let a32_extra_load_store =
        mode & 16 == 0 && matches!(name, "ldrd" | "strd" | "ldrh" | "ldrsh" | "ldrsb" | "strh");
    arm.post_index = !bang && !a32_extra_load_store && wb & 2 != 0;
    let n = usize::from(arm.op_count);
    let stem = ARM
        .lookup('i', r.id)
        .and_then(|n| n.to_str().ok())
        .unwrap_or(name);
    if matches!(stem, "msr" | "mrs") {
        arm.update_flags = false;
    } else if write.contains(&(ARM.reg(Some("cpsr")) as u16)) {
        arm.update_flags = true;
    }
    let vector = stem
        .strip_prefix("vld")
        .or_else(|| stem.strip_prefix("vst"))
        .is_some_and(|s| matches!(s, "1" | "2" | "3" | "4"));
    let load = stem.starts_with("ldm") || stem.starts_with("vldm");
    let multi = load || stem.starts_with("stm") || stem.starts_with("vstm");
    let lane_list = arm.operands.first().is_some_and(|o| o.neon_lane >= 0);
    let mem = arm.operands[..n]
        .iter()
        .position(|o| o.type_ == super::ARM_OP_MEM);
    for (k, op) in arm.operands.iter_mut().take(n).enumerate() {
        op.access = if matches!(stem, "vtbl" | "vtbx") {
            if k == 0 {
                if stem == "vtbx" {
                    3
                } else {
                    2
                }
            } else {
                1
            }
        } else if vector {
            let index = mem.unwrap_or(n);
            if k < index {
                access.first().copied().unwrap_or(0)
            } else if k > index {
                1
            } else {
                let j = if stem.ends_with('1') || (stem.ends_with('2') && !lane_list) {
                    1
                } else {
                    index
                };
                access.get(j).copied().unwrap_or(0)
            }
        } else if matches!(stem, "vldr" | "vstr") && op.type_ == super::ARM_OP_MEM {
            op.__bindgen_anon_1.mem.scale = 1;
            1
        } else if multi && k > 0 {
            access
                .get(usize::from(!(r.size == 2 && load)))
                .copied()
                .unwrap_or(0)
        } else if r.size == 2 && load && k == 0 {
            3
        } else if matches!(
            op.type_,
            super::ARM_OP_PIMM | super::ARM_OP_CIMM | super::ARM_OP_SYSREG
        ) {
            0
        } else if stem == "msr" || stem == "mrs" {
            match (stem, k, op.type_) {
                ("mrs", 0, super::ARM_OP_REG) => 2,
                ("msr", 1, super::ARM_OP_REG) => 1,
                _ => 0,
            }
        } else if matches!(
            stem,
            "ldc" | "ldc2" | "ldcl" | "ldc2l" | "stc" | "stc2" | "stcl" | "stc2l"
        ) {
            if op.type_ == super::ARM_OP_MEM {
                1
            } else {
                0
            }
        } else if mem.is_some_and(|m| k > m) {
            u8::from(op.type_ == super::ARM_OP_REG)
        } else if (name.starts_with("ldr") && name != "ldrd" && op.type_ == super::ARM_OP_MEM && mode & 16 != 0)
            && unsafe { op.__bindgen_anon_1.mem.base } == ARM.reg(Some("pc"))
        {
            1
        } else if matches!(name, "ssat" | "ssat16" | "usat" | "usat16") && k == 2 {
            access.get(1).copied().unwrap_or(0)
        } else if matches!(
            name,
            "mrrc" | "mrrc2" | "mcrr" | "mcrr2" | "mrc" | "mrc2" | "mcr" | "mcr2"
        ) && op.type_ == super::ARM_OP_REG
        {
            access.get(k.saturating_sub(2)).copied().unwrap_or(0)
        } else if name == "vmsr" && k == 1 {
            access.first().copied().unwrap_or(0)
        } else if op.type_ == super::ARM_OP_REG
            && k >= 1
            && op.shift.type_ != 0
            && matches!(
                stem,
                "adc"
                    | "add"
                    | "and"
                    | "bic"
                    | "cmn"
                    | "cmp"
                    | "eor"
                    | "mov"
                    | "mvn"
                    | "orr"
                    | "orn"
                    | "rsb"
                    | "rsc"
                    | "sbc"
                    | "sub"
                    | "teq"
                    | "tst"
            )
        {
            1
        } else {
            access.get(k).copied().unwrap_or(0)
        };
    }
}
