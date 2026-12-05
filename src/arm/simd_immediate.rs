//! Advanced SIMD and MVE modified immediates (AdvSIMDExpandImm).
//! The public operand carries the single element shown in the instruction.
use super::*;

fn expand_integer(cmode: u32, op: bool, byte: u8) -> (&'static str, u64) {
    let value = u64::from(byte);
    match cmode {
        0..=7 => ("i32", value << (8 * (cmode >> 1))),
        8..=11 => ("i16", value << (8 * ((cmode - 8) >> 1))),
        12 => ("i32", (value << 8) | 0xff),
        13 => ("i32", (value << 16) | 0xffff),
        14 if !op => ("i8", value),
        14 => {
            let bytes = std::array::from_fn(|i| if byte & (1 << i) != 0 { 0xff } else { 0 });
            ("i64", u64::from_le_bytes(bytes))
        }
        _ => unreachable!("four-bit cmode 15 uses the floating-point decoder"),
    }
}

pub(super) fn decode(c: Ctx, w: u32) -> Option<Result<Instruction, DecodeError>> {
    // ARM D-register encoding: 1111001i 1D000abc ddddcccc 0Qo1efgh.
    // Thumb moves the high immediate bit i from bit 24 to bit 28.
    let (mask, tag, high_bit) = match c.mode {
        Mode::Arm => (0xfeb8_0090, 0xf280_0010, 24),
        Mode::Thumb => (0xefb8_0090, 0xef80_0010, 28),
    };
    if w & mask != tag {
        return None;
    }
    let d = (((w >> 18) & 16) | ((w >> 12) & 15)) as u16;
    let q = w & (1 << 6) != 0;
    let cmode = (w >> 8) & 15;
    let op = w & (1 << 5) != 0;
    if (q && d & 1 != 0) || (cmode == 15 && op) {
        return Some(Err(c.invalid()));
    }
    let logical = cmode < 12 && cmode & 1 != 0;
    let id = match (logical, op) {
        (true, true) => Id::VBIC,
        (true, false) => Id::VORR,
        (false, true) if cmode != 14 => Id::VMVN,
        _ => Id::VMOV,
    };
    let byte = ((((w >> high_bit) & 1) << 7) | ((w >> 12) & 0x70) | (w & 15)) as u8;
    let (suffix, value, access) = if cmode == 15 {
        (
            "f32",
            OperandValue::FloatingPoint(vfp::fp_immediate(byte)),
            Access(0),
        )
    } else {
        let (suffix, bits) = expand_integer(cmode, op, byte);
        (suffix, OperandValue::Immediate(bits as i64), RD)
    };

    let dest = if q {
        R(R::Q0.0 + d / 2)
    } else {
        R(R::D0.0 + d)
    };
    // MVE's predicate ties the previous Qd even for VMOV/VMVN. The
    // reference retries the NEON table for the Q8-Q15/D-register forms.
    let mve = c.mode == Mode::Thumb && c.mclass && q && d < 16;
    let tied = logical || mve;
    let operands = vec![
        Operand {
            value: OperandValue::Register(dest),
            access: if tied { RW } else { WR },
            shift: None,
        },
        Operand {
            value,
            access,
            shift: None,
        },
    ];
    let mnemonic = format!("{}.{suffix}", id.name().expect("named SIMD instruction"));
    let ctx = if mve { Ctx { cc: None, ..c } } else { c };
    let mut i = ctx.instruction(id, &mnemonic, operands);
    i.writeback = tied;
    i.vector_predicable = mve;
    i.unsigned_immediate_mask = Some(u64::MAX);
    Some(Ok(i))
}
