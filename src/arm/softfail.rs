//! Retry scalar words with reserved fields set to the values selected by TableGen.
use super::*;
include!("simd/softfail.rs");

pub(super) fn thumb_selects(c: Ctx, w: u32, id: Id) -> bool {
    crate::tablegen::traverse(
        include_bytes!("simd/Thumb232.bin"),
        w,
        |p| simd::feature(c, p),
        |op, _, _| {
            Some(
                RECOVERABLE
                    .binary_search_by_key(&op, |s| s.0)
                    .is_ok_and(|i| RECOVERABLE[i].1 == id),
            )
        },
    )
    .unwrap_or(false)
}

pub(super) fn retry(
    c: Ctx,
    w: u32,
    slot: Option<u8>,
    err: DecodeError,
) -> Result<Instruction, DecodeError> {
    let thumb = c.mode == Mode::Thumb;
    if !thumb && w >> 28 == 15 {
        return Err(err);
    }
    let table: &[u8] = if thumb {
        include_bytes!("simd/Thumb232.bin")
    } else {
        include_bytes!("simd/ARM32.bin")
    };
    let select = |word| {
        crate::tablegen::traverse_reserved_bits(
            table,
            word,
            |p| simd::feature(c, p),
            |op, recipe, reserved| Some((op, recipe, reserved)),
        )
    };
    let Some((op, r, mask)) = select(w) else {
        return Err(err);
    };
    let Ok(idx) = RECOVERABLE.binary_search_by_key(&op, |s| s.0) else {
        return Err(err);
    };
    let id = RECOVERABLE[idx].1;
    let mut normalized = w ^ mask;
    // The whole-word address-mode-3 decoder ignores bits 11:8 when Rm is
    // used instead of an immediate displacement. The scalar bitfield helpers
    // similarly ignore the high i bit of a Thumb-2 bitfield instruction.
    if !thumb
        && w & (1 << 22) == 0
        && matches!(
            id,
            Id::STRD
                | Id::STRH
                | Id::STRHT
                | Id::LDRD
                | Id::LDRH
                | Id::LDRHT
                | Id::LDRSH
                | Id::LDRSHT
                | Id::LDRSB
                | Id::LDRSBT
        )
    {
        normalized &= !0xf00;
    }
    if thumb && matches!(id, Id::SBFX | Id::UBFX | Id::BFC | Id::BFI) {
        normalized &= !((1 << 26) | (1 << 5) | (1 << 15));
    }
    if thumb
        && w & 0xff00_0000 == 0xfa00_0000
        && matches!(
            id,
            Id::SXTB
                | Id::SXTB16
                | Id::SXTH
                | Id::UXTB
                | Id::UXTB16
                | Id::UXTH
                | Id::SXTAB
                | Id::SXTAB16
                | Id::SXTAH
                | Id::UXTAB
                | Id::UXTAB16
                | Id::UXTAH
        )
    {
        // The rotate operand only consumes bits 5:4.
        normalized &= !(1 << 6);
    }
    // Register-shift recipes in the EAx/EBx space also leave bit 15
    // unused without an explicit TableGen SoftFail marker.
    if thumb && w & 0xfe00_0000 == 0xea00_0000 {
        normalized &= !(1 << 15);
    }
    if normalized == w
        || select(normalized).is_none_or(|(opcode, recipe, _)| (opcode, recipe) != (op, r))
    {
        return Err(err);
    }
    let result = if thumb {
        thumb2::decode(c, normalized >> 16, normalized & 65535, slot)
    } else {
        a32::decode(c, normalized)
    };
    result.ok().filter(|i| i.id == id).ok_or(err)
}
