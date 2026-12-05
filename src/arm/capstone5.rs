//! Encoding differences in the 5.0.9 ARM decoder.
use super::*;

pub(super) fn a32(
    ctx: Ctx,
    word: u32,
    decoded: Result<Instruction, DecodeError>,
) -> Result<Instruction, DecodeError> {
    let i = decoded.or_else(|err| coprocessor_transfer(ctx, word).ok_or(err))?;
    if matches!(i.id, Id::VSMMLA | Id::VUMMLA | Id::VUSMMLA | Id::VMMLA) {
        return coprocessor_transfer(ctx, word).ok_or_else(|| ctx.invalid());
    }
    // The legacy decoder gives these VFP bfloat encodings to coprocessor 9.
    if word & 0x0f00_0f10 == 0x0e00_0900 && i.mnemonic().contains("bf16") {
        if ctx.v8 {
            return Err(ctx.invalid());
        }
        return coprocessor::operands(ctx, word)
            .map(|v| v.resolve(false))
            .ok_or_else(|| ctx.invalid());
    }
    Ok(i)
}

pub(super) fn coprocessor_transfer(ctx: Ctx, word: u32) -> Option<Instruction> {
    // Unconditional *2 memory transfers can use coprocessors 10 and 11
    // in the release decoder. Exclude the overlapping double-register forms.
    if ctx.v8 || word & 0xfe00_0000 != 0xfc00_0000 || word & 0x0fe0_0000 == 0x0c40_0000 {
        return None;
    }
    coprocessor::operands(ctx, word).map(|i| i.resolve(false))
}

pub(super) fn thumb_fallback(ctx: Ctx, word: u32) -> Option<Instruction> {
    if ctx.v8 && word >> 24 == 0xfb {
        // The released scalar DSP table takes priority over overlapping NEON.
        if let Ok(i) = thumb2::decode(Ctx { v8: false, ..ctx }, word >> 16, word & 0xffff, None) {
            return Some(i);
        }
    }
    if !ctx.v8 {
        return coprocessor_transfer(ctx, word);
    }
    // The 5.x Thumb decoder tries v8 NEON even outside the usual prefix.
    let neon = word & 0xf3ff_ffff;
    let candidate = crate::tablegen::traverse(
        include_bytes!("simd/v8NEON32.bin"),
        neon,
        |pred| simd::feature(ctx, pred),
        |op, recipe, _| simd::record(Ctx { cc: None, ..ctx }, neon, op, recipe),
    );
    if let Some(mut i) = candidate {
        i.preserve_thumb_predicates = true;
        return Some(i.resolve(false));
    }
    coprocessor_transfer(ctx, word)
}

pub(super) fn thumb_fields(first: u32, second: u32) -> (u32, u32) {
    if matches!(first & 0xfff0, 0xfa90 | 0xfab0) && second & 0xf0c0 == 0xf080 {
        // REV and CLZ combine both copies of the source register field.
        let rm = (first | second) & 15;
        (first | rm, second | rm)
    } else if first & 0xfe00 == 0xea00 {
        // Data-processing shifted-register recipes omit bit 15.
        (first, second & 0x7fff)
    } else {
        (first, second)
    }
}

pub(super) fn thumb(ctx: Ctx, half: u32) -> Option<Instruction> {
    if !ctx.v8 {
        return None;
    }
    let (id, name, value) = if half & 0xffc0 == 0xba80 {
        (Id::HLT, "hlt", half & 63)
    } else if half & 0xffe0 == 0xb600 {
        (Id::SETPAN, "setpan", (half >> 3) & 1)
    } else {
        return None;
    };
    Some(
        Ctx { cc: None, ..ctx }
            .instruction(id, name, vec![imm(value)])
            .resolve(false),
    )
}
