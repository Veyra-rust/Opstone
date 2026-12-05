//! SIMD table lookup, VFP multiple transfers and secure register-list clearing.
use super::*;
include!("simd/register_lists.rs");

fn id(opcode: u16) -> Option<Id> {
    LISTS
        .binary_search_by_key(&opcode, |s| s.0)
        .ok()
        .map(|k| LISTS[k].1)
}

fn member(r: R, access: Access) -> Operand {
    Operand {
        value: OperandValue::Register(r),
        access,
        shift: None,
    }
}

fn list(first: R, count: u8, access: Access) -> Operand {
    Operand {
        value: OperandValue::VectorList {
            first,
            count,
            stride: 1,
            lane: None,
            all_lanes: false,
        },
        access,
        shift: None,
    }
}

pub(super) fn table_lookup(c: Ctx, w: u32, opcode: u16) -> Option<Instruction> {
    let id = id(opcode)?;
    let d = R(R::D0.0 + (((w >> 12) & 15) | ((w >> 18) & 16)) as u16);
    let n = ((w >> 16) & 15) | ((w >> 3) & 16);
    let count = (((w >> 8) & 3) + 1) as u8;
    if n == 31 && count == 2 {
        return None;
    }
    let m = R(R::D0.0 + ((w & 15) | ((w >> 1) & 16)) as u16);
    let wb = id == Id::VTBX;
    let mut i = c.instruction(
        id,
        if wb { "vtbx.8" } else { "vtbl.8" },
        vec![
            member(d, if wb { RW } else { WR }),
            list(R(R::D0.0 + n as u16), count, RD),
            member(m, RD),
        ],
    );
    i.writeback = wb;
    Some(i)
}

pub(super) fn vfp(c: Ctx, w: u32) -> Option<Instruction> {
    if w & 0x0e00_0e00 != 0x0c00_0a00 {
        return None;
    }
    let id = crate::tablegen::traverse(
        include_bytes!("simd/VFP32.bin"),
        w,
        |p| simd::feature(c, p),
        |op, _, _| id(op),
    )?;
    // VSCCLRM uses a space interpreted as a load-multiple from PC in 5.0.9.
    let id = if c.capstone5 && id == Id::VSCCLRM {
        Id::VLDMIA
    } else {
        id
    };
    let d = w & (1 << 8) != 0;
    let idx = ((w >> 12) & 15) as u8;
    let extension = ((w >> 22) & 1) as u8;
    let start = if d {
        idx | (extension << 4)
    } else {
        (idx << 1) | extension
    };
    let first = R((if d { R::D0 } else { R::S0 }).0 + u16::from(start));
    // The pinned S/D register-list decoder clamps unpredictable lengths.
    let count = ((w as u8) >> u32::from(d))
        .clamp(1, if d { 16 } else { 32 })
        .min(32 - start);
    if id == Id::VSCCLRM {
        let mut ops = Vec::with_capacity(usize::from(count) + 1);
        ops.extend((0..count).map(|n| member(R(first.0 + u16::from(n)), WR)));
        ops.push(member(R::VPR, WR));
        return Some(c.instruction(id, "vscclrm", ops));
    }
    let wb = w & (1 << 21) != 0;
    let load = w & (1 << 20) != 0;
    let rn = (w >> 16) & 15;
    let alias = wb && rn == 13 && matches!(id, Id::VLDMIA | Id::VSTMDB);
    let regs = list(first, count, if load { WR } else { RD });
    let mut i = if alias {
        let mut i = c.instruction(id, if load { "vpop" } else { "vpush" }, vec![regs]);
        if c.mode == Mode::Thumb || c.cc.is_none() {
            i.read(R::SP);
            i.write(R::SP);
        }
        i
    } else {
        c.instruction(
            id,
            id.name()?,
            vec![reg(rn, if wb { RW } else { RD }), regs],
        )
    };
    i.writeback = wb;
    i.base_bang = wb && !alias;
    Some(i)
}

pub(super) fn thumb_multiple(c: Ctx, w: u32) -> bool {
    crate::tablegen::traverse(
        include_bytes!("simd/Thumb232.bin"),
        w,
        |p| simd::feature(c, p),
        |op, _, _| matches!(id(op)?, Id::LDM | Id::LDMDB | Id::STM | Id::STMDB).then_some(()),
    )
    .is_some()
}

pub(super) fn reserved(c: Ctx, w: u32) -> bool {
    if w & 0x0e40_0f01 == 0x0c40_0b01 && w >> 28 != 15 {
        // The pre-VFPv2 extended double-list encodings only expose D0-D15.
        let low = w & !(1 << 22);
        return crate::tablegen::traverse(
            include_bytes!("simd/VFP32.bin"),
            low,
            |p| simd::feature(c, p),
            |op, _, _| {
                matches!(
                    id(op)?,
                    Id::FLDMIAX | Id::FLDMDBX | Id::FSTMIAX | Id::FSTMDBX
                )
                .then_some(())
            },
        )
        .is_some();
    }
    let t = c.mode == Mode::Thumb;
    if t && !matches!(w >> 24, 0xef | 0xff) || !t && w >> 28 != 15 {
        return false;
    }
    let neon = if t {
        (w & 0xf0ff_ffff) | ((w & 0x1000_0000) >> 4) | 0x1200_0000
    } else {
        w
    };
    crate::tablegen::traverse(
        include_bytes!("simd/NEONData32.bin"),
        neon,
        |p| simd::feature(c, p),
        |op, _, _| {
            Some(match id(op)? {
                Id::VTBL | Id::VTBX => (neon >> 8) & 3 == 1 && (neon & 0x000f_0080) == 0x000f_0080,
                Id::VSHLL => neon & (1 << 12) != 0,
                _ => false,
            })
        },
    )
    .unwrap_or(false)
}

pub(super) fn clear_gpr(c: Ctx, w: u32) -> Option<Result<Instruction, DecodeError>> {
    crate::tablegen::traverse(
        include_bytes!("simd/Thumb232.bin"),
        w,
        |p| simd::feature(c, p),
        |op, _, _| {
            if id(op)? != Id::CLRM {
                return None;
            }
            let mask = w & 0xdfff;
            if mask == 0 {
                return Some(Err(c.invalid()));
            }
            let ops = (0..16)
                .filter(|b| mask & (1 << b) != 0)
                .map(|b| member(if b == 15 { R::APSR } else { gpr(b) }, RD))
                .collect();
            Some(Ok(c.instruction(Id::CLRM, "clrm", ops)))
        },
    )
}
