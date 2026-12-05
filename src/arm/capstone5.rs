//! Encoding differences in the 5.0.9 ARM decoder.
use super::*;

fn assigned_to_coprocessor(word: u32, id: Id) -> bool {
    word & 0xff00_0f10 == 0xfe00_0d00 && matches!(id, Id::VSUDOT | Id::VUSDOT)
        || word & 0xff00_0f10 == 0xfe00_0810 && matches!(id, Id::VFMAL | Id::VFMSL)
}

pub(super) fn a32(
    ctx: Ctx,
    word: u32,
    decoded: Result<Instruction, DecodeError>,
) -> Result<Instruction, DecodeError> {
    if word >> 28 != 15 && word & 0x0fff_ff00 == 0x0320_f000 {
        if let Some(i) = legacy_hint(ctx, word & 255) {
            return Ok(i);
        }
    }
    if let Some(v) = vfp(ctx, word) {
        return v;
    }
    let system = if word >> 28 != 15 && word & 0x0fff_ffff == 0x0160_006e {
        Some((Id::ERET, "eret", vec![]))
    } else if ctx.v8 && word & 0xfff0_00f0 == 0xe100_0070 {
        Some((
            Id::HLT,
            "hlt",
            vec![imm((word >> 4 & 0xfff0) | (word & 15))],
        ))
    } else if ctx.v8 && word & 0xfff0_00f0 == 0xf110_0000 {
        Some((Id::SETPAN, "setpan", vec![imm(word >> 9 & 1)]))
    } else if matches!(word, 0xe7ff_defe | 0xe7fe_def0) {
        Some((Id::TRAP, "trap", vec![]))
    } else {
        None
    };
    if let Some((id, name, ops)) = system {
        return Ok(ctx.instruction(id, name, ops).resolve(false));
    }
    let i = decoded.or_else(|err| coprocessor_transfer(ctx, word).ok_or(err))?;
    if assigned_to_coprocessor(word, i.id) {
        return if ctx.v8 {
            Err(ctx.invalid())
        } else {
            coprocessor::operands(ctx, word)
                .map(|v| v.resolve(false))
                .ok_or_else(|| ctx.invalid())
        };
    }
    if word & 0xff00_0f10 == 0xfe00_0b10 && matches!(i.id, Id::VDUP | Id::VMOV)
        || !ctx.v8 && word & 0xff80_0f10 == 0xf300_0f10 && matches!(i.id, Id::VMINNM | Id::VMAXNM)
    {
        return Err(ctx.invalid());
    }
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
    let crypto = (word & 0xf0ff_ffff) | ((word >> 4) & 0x0100_0000) | 0x1200_0000;
    for (table, encoding) in [
        (include_bytes!("simd/v8Crypto32.bin").as_slice(), crypto),
        (
            include_bytes!("simd/v8NEON32.bin").as_slice(),
            word & 0xf3ff_ffff,
        ),
    ] {
        if let Some(mut i) = crate::tablegen::traverse(
            table,
            encoding,
            |pred| simd::feature(ctx, pred),
            |op, recipe, _| simd::record(Ctx { cc: None, ..ctx }, encoding, op, recipe),
        ) {
            i.preserve_thumb_predicates = true;
            return Some(i.resolve(false));
        }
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
fn legacy_hint(ctx: Ctx, n: u32) -> Option<Instruction> {
    let (name, ops) = match n {
        16 => ("esb", vec![]),
        18 if ctx.mode == Mode::Arm && ctx.cc.is_some_and(|c| c < 14) => ("hint", vec![imm(n)]),
        13 | 15 | 22 | 29 | 45 => ("hint", vec![imm(n)]),
        _ => return None,
    };
    Some(
        ctx.instruction(Id::HINT, name, ops)
            .resolve(ctx.mode == Mode::Thumb),
    )
}

fn fp(reg: R) -> Operand {
    Operand {
        value: OperandValue::Register(reg),
        access: Access(0),
        shift: None,
    }
}

fn vfp(ctx: Ctx, w: u32) -> Option<Result<Instruction, DecodeError>> {
    let cond = w >> 28;
    if cond != 15 && w & 0x0fe0_ffff == 0x0c20_0a00 {
        let load = w & (1 << 20) != 0;
        let (id, name) = if load {
            (Id::VLLDM, "vlldm")
        } else {
            (Id::VLSTM, "vlstm")
        };
        return Some(Ok(ctx
            .instruction(id, name, vec![reg(w >> 16 & 15, Access(0))])
            .resolve(false)));
    }
    if ctx.v8 && cond != 15 && w & 0x0fbf_0fd0 == 0x0eb9_0bc0 {
        let s = R(R::S0.0 + (((w >> 12 & 15) << 1) | (w >> 22 & 1)) as u16);
        let d = R(R::D0.0 + ((w & 15) | ((w >> 5 & 1) << 4)) as u16);
        return Some(Ok(ctx
            .instruction(Id::VJCVT, "vjcvt.s32.f64", vec![fp(s), fp(d)])
            .resolve(false)));
    }
    if ctx.v8 && w & 0xff00_0f10 == 0xfe00_0800 {
        let single = w & (1 << 23) != 0;
        let quad = w & (1 << 6) != 0;
        let vd = (w >> 12 & 15) | (w >> 18 & 16);
        let vn = (w >> 16 & 15) | (w >> 3 & 16);
        if quad && (vd | vn) & 1 != 0 {
            return Some(Err(ctx.invalid()));
        }
        let rg = |n: u32| {
            if quad {
                R(R::Q0.0 + (n / 2) as u16)
            } else {
                R(R::D0.0 + n as u16)
            }
        };
        let vm = (w & 15) | if single { w >> 1 & 16 } else { 0 };
        let elem = Operand {
            value: OperandValue::VectorElement {
                reg: R(R::D0.0 + vm as u16),
                lane: if single { 0 } else { (w >> 5 & 1) as u8 },
            },
            access: Access(0),
            shift: None,
        };
        return Some(Ok(ctx
            .instruction(
                Id::VCMLA,
                if single { "vcmla.f32" } else { "vcmla.f16" },
                vec![fp(rg(vd)), fp(rg(vn)), elem, imm((w >> 20 & 3) * 90)],
            )
            .resolve(false)));
    }
    None
}

pub(super) fn wide(
    ctx: Ctx,
    w: u32,
    decoded: Result<Instruction, DecodeError>,
) -> Result<Instruction, DecodeError> {
    if w & 0xffff_ff00 == 0xf3af_8000 {
        if let Some(i) = legacy_hint(ctx, w & 255) {
            return Ok(i);
        }
    }
    if decoded
        .as_ref()
        .is_ok_and(|i| assigned_to_coprocessor(w, i.id))
    {
        return if ctx.v8 {
            thumb_fallback(ctx, w)
        } else {
            coprocessor::operands(ctx, w).map(|v| v.resolve(false))
        }
        .ok_or_else(|| ctx.invalid());
    }
    if !ctx.v8
        && w & 0xff80_0f10 == 0xff00_0f10
        && decoded
            .as_ref()
            .is_ok_and(|i| matches!(i.id, Id::VMINNM | Id::VMAXNM))
    {
        return Err(ctx.invalid());
    }
    if let Some(out) = vfp(ctx, w) {
        return out;
    }
    if w & 0xfbff_8000 == 0xf20f_0000 || w & 0xfbff_8000 == 0xf2af_0000 {
        let sub = w & (1 << 23) != 0;
        let v = (w >> 15 & 0x800) | (w >> 4 & 0x700) | (w & 255);
        return Ok(ctx
            .instruction(
                if sub { Id::SUBW } else { Id::ADDW },
                if sub { "subw" } else { "addw" },
                vec![reg(w >> 8 & 15, WR), reg(15, RD), imm(v)],
            )
            .resolve(false));
    }
    if w & 0xfff0_00f0 == 0xfb00_0010 {
        return Ok(ctx
            .instruction(
                Id::MLS,
                "mls",
                vec![
                    reg(w >> 8 & 15, WR),
                    reg(w >> 16 & 15, RD),
                    reg(w & 15, RD),
                    reg(w >> 12 & 15, RD),
                ],
            )
            .resolve(false));
    }
    if w & 0xffff_0f00 == 0xea5f_0f00 {
        // The released table also accepts PC as the shift destination and source.
        let amount = (w >> 10 & 28) | (w >> 6 & 3);
        let (id, name, amount) = match (w >> 4 & 3, amount) {
            (0, 0) => (Id::MOV, "mov", None),
            (0, n) => (Id::LSL, "lsl", Some(n)),
            (1, n) => (Id::LSR, "lsr", Some(if n == 0 { 32 } else { n })),
            (2, n) => (Id::ASR, "asr", Some(if n == 0 { 32 } else { n })),
            (3, 0) => (Id::RRX, "rrx", None),
            (_, n) => (Id::ROR, "ror", Some(n)),
        };
        let mut ops = vec![reg(15, WR), reg(w & 15, RD)];
        ops.extend(amount.map(imm));
        let mut i = ctx.instruction(id, name, ops);
        i.flags(true);
        if id == Id::RRX {
            i.read(R::CPSR);
        }
        return Ok(i.resolve(id != Id::RRX));
    }
    // These prefetch selectors do not accept PC as their base. Neighboring
    // load selectors can be rewritten to a literal PLD by DecodeT2LoadLabel.
    if w & 0xffff_f000 == 0xf8bf_f000
        || w & 0xffff_ff00 == 0xf83f_fc00
        || w & 0xffff_ffc0 == 0xf83f_f000
    {
        return Err(ctx.invalid());
    }
    if w & 0xff70_f0f0 == 0xf320_0010
        && decoded
            .as_ref()
            .is_ok_and(|i| matches!(i.id, Id::SSAT | Id::USAT))
    {
        return thumb_fallback(ctx, w).ok_or_else(|| ctx.invalid());
    }
    if ctx.mclass && w & 0xfff0_ffff == 0xf3c0_8f00 {
        return Err(ctx.invalid());
    }
    if ctx.v8 && (0xf78f8001..=0xf78f8003).contains(&w) {
        let (id, n) = [
            (Id::DCPS1, "dcps1"),
            (Id::DCPS2, "dcps2"),
            (Id::DCPS3, "dcps3"),
        ][(w & 3) as usize - 1];
        return Ok(ctx.instruction(id, n, vec![]).resolve(false));
    }
    if !ctx.mclass && w & 0xffff_f800 == 0xf3af_8000 {
        let imod = w >> 9 & 3;
        let mode = w & 0x100 != 0;
        if mode || imod >= 2 {
            if imod == 1 || !mode && w & 31 != 0 {
                return Err(ctx.invalid());
            }
            let n = match imod {
                2 => "cpsie",
                3 => "cpsid",
                _ => "cps",
            };
            let mut i = ctx.instruction(Id::CPS, n, if mode { vec![imm(w & 31)] } else { vec![] });
            if imod != 0 {
                i.cps_flags = Some((w >> 5 & 7) as u8);
            }
            return Ok(i.resolve(!mode));
        }
    }
    decoded
}
