//! Bit manipulation, scalar multiply/divide and exclusive word transfers.
use super::*;

fn named(c: Ctx, id: Id, operands: Vec<Operand>) -> Instruction {
    c.instruction(id, id.name().expect("named scalar instruction"), operands)
}

fn bitfield(
    c: Ctx,
    id: Id,
    rd: u32,
    rn: u32,
    lsb: u32,
    msb_or_width: u32,
) -> Result<Instruction, DecodeError> {
    let insert = matches!(id, Id::BFI | Id::BFC);
    let width = if insert {
        msb_or_width.checked_sub(lsb).ok_or_else(|| c.invalid())? + 1
    } else {
        msb_or_width + 1
    };
    if lsb + width > 32 {
        return Err(c.invalid());
    }
    let mut ops = vec![reg(rd, if insert { RW } else { WR })];
    if id != Id::BFC {
        ops.push(reg(rn, RD));
    }
    ops.extend([imm(lsb), imm(width)]);
    let mut i = named(c, id, ops);
    i.writeback = insert;
    Ok(i)
}
fn extend(c: Ctx, kind: u32, rd: u32, rn: u32, rm: u32, rot: u32) -> Option<Instruction> {
    let (base, acc) = match kind {
        0 => (Id::SXTB16, Id::SXTAB16),
        2 => (Id::SXTB, Id::SXTAB),
        3 => (Id::SXTH, Id::SXTAH),
        4 => (Id::UXTB16, Id::UXTAB16),
        6 => (Id::UXTB, Id::UXTAB),
        7 => (Id::UXTH, Id::UXTAH),
        _ => return None,
    };
    let mut src = reg(rm, RD);
    if rot != 0 {
        src.shift = shifted(3, rot * 8);
    }
    let mut ops = vec![reg(rd, WR)];
    if rn != 15 {
        ops.push(reg(rn, RD));
    }
    ops.push(src);
    Some(named(c, if rn == 15 { base } else { acc }, ops))
}
pub(super) fn a32(c: Ctx, w: u32) -> Option<Result<Instruction, DecodeError>> {
    let rd = (w >> 12) & 15;
    let rn = (w >> 16) & 15;
    let rm = w & 15;
    let rs = (w >> 8) & 15;
    if let Some(i) = dsp(c, w) {
        return Some(Ok(i));
    }
    let i = match w & 0x0fe0_0070 {
        0x07a0_0050 | 0x07e0_0050 | 0x07c0_0010 => {
            let id = if w & (1 << 22) == 0 {
                Id::SBFX
            } else if w & (1 << 21) != 0 {
                Id::UBFX
            } else if rm == 15 {
                Id::BFC
            } else {
                Id::BFI
            };
            return Some(bitfield(c, id, rd, rm, (w >> 7) & 31, (w >> 16) & 31));
        }
        _ if w & 0x0f9f_0f70 == 0x069f_0f30 => {
            let id = match ((w >> 21) & 3, (w >> 7) & 1) {
                (1, 0) => Id::REV,
                (1, 1) => Id::REV16,
                (3, 0) => Id::RBIT,
                (3, 1) => Id::REVSH,
                _ => return None,
            };
            named(c, id, vec![reg(rd, WR), reg(rm, RD)])
        }
        _ if w & 0x0f80_03f0 == 0x0680_0070 => extend(c, (w >> 20) & 7, rd, rn, rm, (w >> 10) & 3)?,
        _ if w & 0x0fd0_f0f0 == 0x0710_f010 => named(
            c,
            if w & (1 << 21) != 0 {
                Id::UDIV
            } else {
                Id::SDIV
            },
            vec![reg(rn, WR), reg(rm, RD), reg(rs, RD)],
        ),
        _ if w & 0x0ff0_00f0 == 0x0060_0090 => named(
            c,
            Id::MLS,
            vec![reg(rn, WR), reg(rm, RD), reg(rs, RD), reg(rd, RD)],
        ),
        _ if w & 0x0ff0_0fff == 0x0190_0f9f => xfer(
            c,
            Id::LDREX,
            "ldrex",
            rd,
            memory(rn, None, 0, false, RD),
            true,
            false,
        ),
        _ if w & 0x0ff0_0ff0 == 0x0180_0f90 => named(
            c,
            Id::STREX,
            vec![reg(rd, WR), reg(rm, RD), memory(rn, None, 0, false, RW)],
        ),
        _ => return None,
    };
    Some(Ok(i))
}
pub(super) fn thumb(c: Ctx, a: u32, b: u32) -> Option<Result<Instruction, DecodeError>> {
    let rn = a & 15;
    let rd = (b >> 8) & 15;
    let rm = b & 15;
    let rt = b >> 12;
    if let Some(i) = dsp(c, (a << 16) | b) {
        return Some(Ok(i));
    }
    let i = match a & 0xfff0 {
        0xf340 | 0xf360 | 0xf3c0 if b & 0x8020 == 0 => {
            let id = match a & 0xf0 {
                0x40 => Id::SBFX,
                0xc0 => Id::UBFX,
                _ if rn == 15 => Id::BFC,
                _ => Id::BFI,
            };
            return Some(bitfield(
                c,
                id,
                rd,
                rn,
                ((b >> 10) & 28) | ((b >> 6) & 3),
                b & 31,
            ));
        }
        0xfa90 | 0xfab0 if b & 0xf0c0 == 0xf080 && rn == rm => {
            let id = if a & 0x20 != 0 {
                if b & 0x30 != 0 {
                    return None;
                }
                Id::CLZ
            } else {
                [Id::REV, Id::REV16, Id::RBIT, Id::REVSH][((b >> 4) & 3) as usize]
            };
            let mut i = named(c, id, vec![reg(rd, WR), reg(rm, RD)]);
            if !matches!(id, Id::RBIT | Id::CLZ) {
                i.mnemonic.push_str(".w");
            }
            i
        }
        _ if a & 0xff80 == 0xfa00 && b & 0xf0c0 == 0xf080 => {
            let code = *[3, 7, 0, 4, 2, 6].get(((a >> 4) & 7) as usize)?;
            let mut i = extend(c, code, rd, rn, rm, (b >> 4) & 3)?;
            if rn == 15 && code & 3 != 0 {
                i.mnemonic.push_str(".w");
            }
            i
        }
        _ if a & 0xff80 == 0xfa00 && b & 0xf0f0 == 0xf000 => {
            let id = [Id::LSL, Id::LSR, Id::ASR, Id::ROR][((a >> 5) & 3) as usize];
            let mut i = named(c, id, vec![reg(rd, WR), reg(rn, RD), reg(rm, RD)]);
            if a & 16 != 0 {
                i.flags(true);
            }
            i.mnemonic.push_str(".w");
            i
        }
        0xfb90 | 0xfbb0 if b & 0xf0f0 == 0xf0f0 => named(
            c,
            if a & 32 == 0 { Id::SDIV } else { Id::UDIV },
            vec![reg(rd, WR), reg(rn, RD), reg(rm, RD)],
        ),
        0xfb80 | 0xfba0 | 0xfbc0 | 0xfbe0 if b & 0xf0 == 0 => {
            let id = [Id::SMULL, Id::UMULL, Id::SMLAL, Id::UMLAL][((a >> 5) & 3) as usize];
            let acc = a & 64 != 0;
            let rw = if acc { RW } else { WR };
            let mut i = named(
                c,
                id,
                vec![reg(rt, rw), reg(rd, rw), reg(rn, RD), reg(rm, RD)],
            );
            i.writeback = acc;
            i
        }
        0xe850 if rd == 15 => xfer(
            c,
            Id::LDREX,
            "ldrex",
            rt,
            memory(rn, None, ((b & 255) * 4) as i32, false, RD),
            true,
            false,
        ),
        0xe840 => named(
            c,
            Id::STREX,
            vec![
                reg(rd, WR),
                reg(rt, RD),
                memory(rn, None, ((b & 255) * 4) as i32, false, WR),
            ],
        ),
        _ => return None,
    };
    Some(Ok(i))
}

include!("simd/media_special.rs");

// Scalar DSP opcodes have different A32 and T32 bit positions. The generated
// tables select the opcode and simple register recipes for each instruction set.
fn dsp(c: Ctx, w: u32) -> Option<Instruction> {
    let thumb = c.mode == Mode::Thumb;
    if (thumb && !matches!(w >> 24, 0xea | 0xf3 | 0xfa | 0xfb))
        || (!thumb && !matches!((w >> 25) & 7, 0 | 3))
    {
        return None;
    }
    let table: &[u8] = if thumb {
        include_bytes!("simd/Thumb232.bin")
    } else {
        include_bytes!("simd/ARM32.bin")
    };
    crate::tablegen::traverse(
        table,
        w,
        |p| simd::feature(c, p),
        |op, recipe, _| {
            if let Ok(k) = SPECIAL.binary_search_by_key(&op, |s| s.0) {
                Some(saturate_or_pack(c, w, SPECIAL[k].1))
            } else {
                simd::record(c, w, op, recipe)
            }
        },
    )
}

fn saturate_or_pack(c: Ctx, w: u32, id: Id) -> Instruction {
    let thumb = c.mode == Mode::Thumb;
    let rd = (w >> if thumb { 8 } else { 12 }) & 15;
    let amount = if thumb {
        ((w >> 10) & 28) | ((w >> 6) & 3)
    } else {
        (w >> 7) & 31
    };
    if matches!(id, Id::PKHBT | Id::PKHTB) {
        let mut rm = reg(w & 15, RD);
        rm.shift = shifted(if id == Id::PKHTB { 2 } else { 0 }, amount);
        return named(c, id, vec![reg(rd, WR), reg((w >> 16) & 15, RD), rm]);
    }
    let narrow = matches!(id, Id::SSAT16 | Id::USAT16);
    let sat = (if thumb { w } else { w >> 16 }) & if narrow { 15 } else { 31 };
    let signed = matches!(id, Id::SSAT | Id::SSAT16);
    let mut src = reg((w >> if thumb { 16 } else { 0 }) & 15, RD);
    if !narrow {
        let asr = w >> if thumb { 21 } else { 6 } & 1 != 0;
        src.shift = shifted(if asr { 2 } else { 0 }, amount);
    }
    named(c, id, vec![reg(rd, WR), imm(sat + u32::from(signed)), src])
}
