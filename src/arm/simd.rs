//! Generated register and immediate forms of Advanced SIMD and crypto instructions.
use super::*;
mod tables;

#[derive(Clone, Copy)]
enum Kind {
    DReg,
    SReg,
    MveQ,
    Right(u8),
    QReg,
    Gpr,
    Immediate,
    Literal(u8),
    Rotation(u16, u8),
    OddGpr,
    ScaleMve,
    ScaleNeon,
    PowerTwo,
    ElementWidth,
    LongShift,
}

struct Spec {
    id: Id,
    mnemonic: &'static str,
    ops: &'static [(Kind, u8, Access, u8)],
    read: &'static [R],
    written: &'static [R],
    writeback: bool,
}

const FEATURES: &[u8] = include_bytes!("simd/features.bin");
const DATA: &[u8] = include_bytes!("simd/NEONData32.bin");
const DUP: &[u8] = include_bytes!("simd/NEONDup32.bin");
const V8: &[u8] = include_bytes!("simd/v8NEON32.bin");
const CRYPTO: &[u8] = include_bytes!("simd/v8Crypto32.bin");

pub(super) fn record(c: Ctx, w: u32, opcode: u16, recipe: usize) -> Option<Instruction> {
    if w & 0xffb0_0c10 == 0xf3b0_0800 {
        return vector_lists::table_lookup(c, w, opcode);
    }
    let key = (opcode, recipe as u16);
    let row = tables::ROWS
        .binary_search_by_key(&key, |r| (r.0, r.1))
        .ok()?;
    let spec = &tables::SPECS[usize::from(tables::ROWS[row].2)];
    let mut ops = Vec::with_capacity(spec.ops.len());
    let mut decimal = false;
    for &(kind, index, access, lane) in spec.ops {
        let n = tables::field(w, index);
        let value = match kind {
            Kind::MveQ if n <= 7 => OperandValue::Register(R(R::Q0.0 + n as u16)),
            Kind::MveQ => return None,
            Kind::Right(width) => OperandValue::Immediate(i64::from(width) - i64::from(n)),
            Kind::SReg => OperandValue::Register(R(R::S0.0 + n as u16)),
            Kind::DReg => OperandValue::Register(R(R::D0.0 + n as u16)),
            Kind::QReg if n & 1 == 0 => OperandValue::Register(R(R::Q0.0 + (n / 2) as u16)),
            Kind::QReg => return None,
            Kind::Gpr => OperandValue::Register(gpr(n)),
            Kind::Immediate => OperandValue::Immediate(i64::from(n)),
            Kind::Literal(v) => {
                decimal = v != 0;
                OperandValue::Immediate(i64::from(v))
            }
            Kind::Rotation(step, offset) => {
                decimal = true;
                OperandValue::Immediate(i64::from(n) * i64::from(step) + i64::from(offset))
            }
            Kind::OddGpr if n <= 10 => OperandValue::Register(gpr(n + 1)),
            Kind::OddGpr => return None,
            Kind::LongShift => OperandValue::Immediate(if n == 0 { 32 } else { n.into() }),
            Kind::ElementWidth => OperandValue::Immediate(8 << n),
            Kind::PowerTwo => OperandValue::Immediate(1 << n),
            Kind::ScaleMve => OperandValue::Immediate(i64::from(64 - n)),
            Kind::ScaleNeon if n >= 32 => OperandValue::Immediate(i64::from(64 - n)),
            Kind::ScaleNeon => return None,
        };
        let value = match value {
            OperandValue::Register(reg) if lane != 255 => OperandValue::VectorElement {
                reg,
                lane: tables::field(w, lane) as u8,
            },
            v => v,
        };
        ops.push(Operand {
            value,
            access,
            shift: None,
        });
    }
    let mut i = c.instruction(spec.id, spec.mnemonic, ops);
    i.writeback = spec.writeback;
    i.decimal_immediates = decimal;
    i.vector_predicable = mve::predicable(opcode);
    for &r in spec.read {
        i.read(r);
    }
    for &r in spec.written {
        i.write(r);
    }
    Some(i)
}

const VFP: &[u8] = include_bytes!("simd/VFP32.bin");
const VFP_V8: &[u8] = include_bytes!("simd/VFPV832.bin");

pub(super) fn feature(c: Ctx, index: u32) -> bool {
    let mode = usize::from(c.mode == Mode::Thumb)
        | (usize::from(c.mclass) << 1)
        | (usize::from(c.v8) << 2);
    FEATURES[index as usize] & (1 << mode) != 0
}

fn allocated_simd(c: Ctx, t: &[u8], w: u32) -> bool {
    crate::tablegen::traverse(
        t,
        w,
        |p| feature(c, p),
        |_, r, _| tables::valid_simd_operands(r, w).then_some(()),
    )
    .is_some()
}

pub(super) fn same_vfp_leaf(c: Ctx, word: u32, canonical: u32) -> bool {
    let leaf = |w| {
        crate::tablegen::traverse(
            VFP,
            w,
            |p| feature(c, p),
            |op, recipe, _| Some((op, recipe)),
        )
    };
    leaf(word).is_some_and(|selected| Some(selected) == leaf(canonical))
}

pub(super) fn thumb_scalar_vfp(c: Ctx, w: u32) -> bool {
    w >> 28 == 14 && allocated_simd(c, VFP, w)
}

/// Float encodings share coprocessor opcode space. Reserve the corresponding
/// entries even when their operand decoder is still missing.
pub(super) fn vfp_encoding(c: Ctx, w: u32) -> bool {
    (w >> 28 != 15 && (c.mode == Mode::Arm || w >> 28 == 14) && allocated_simd(c, VFP, w))
        || allocated_simd(c, VFP_V8, w)
}

pub(super) fn decode(c: Ctx, w: u32) -> Option<Instruction> {
    let thumb = c.mode == Mode::Thumb;
    let walk = |t: &[u8], word, skip_predicates: bool| {
        let ctx = if thumb && skip_predicates {
            Ctx { cc: None, ..c }
        } else {
            c
        };
        crate::tablegen::traverse(
            t,
            word,
            |p| feature(c, p),
            |op, recipe, _| record(ctx, word, op, recipe),
        )
        .map(|mut i| {
            i.preserve_thumb_predicates = thumb && skip_predicates;
            i
        })
    };
    if let Some(i) = walk(VFP_V8, w, true) {
        return Some(i);
    }
    if thumb {
        if w >> 28 == 14 {
            if let Some(i) = walk(DUP, w, false) {
                return Some(i);
            }
        }
        if (w >> 24) & 15 != 15 {
            return None;
        }
        let neon = (w & 0xf0ff_ffff) | ((w & 0x1000_0000) >> 4) | 0x1200_0000;
        walk(DATA, neon, false)
            .or_else(|| walk(CRYPTO, neon, true))
            .or_else(|| walk(V8, w & 0xf3ff_ffff, true))
    } else {
        walk(DATA, w, false)
            .or_else(|| walk(DUP, w, false))
            .or_else(|| walk(V8, w, true))
            .or_else(|| walk(CRYPTO, w, true))
    }
}

/// MVE has priority over overlapping Thumb-2 and Advanced SIMD encodings.
pub(super) fn mve(c: Ctx, w: u32) -> Option<Result<Instruction, DecodeError>> {
    crate::tablegen::traverse(
        include_bytes!("simd/MVE32.bin"),
        w,
        |p| feature(c, p),
        |op, recipe, _| {
            if !tables::valid_mve_regs(op, recipe, w) {
                return None;
            }
            let c = if mve::scalar_predicable(op) {
                c
            } else {
                Ctx { cc: None, ..c }
            };
            if let Some(extra) = mve::extra(c, w, op) {
                return Some(extra);
            }
            Some(
                record(c, w, op, recipe).ok_or_else(|| c.unsupported("M-profile Vector Extension")),
            )
        },
    )
}

pub(super) fn invalid_neon_conversion(c: Ctx, w: u32) -> bool {
    if w & 0xfe80_0c10 != 0xf280_0c10 {
        return false;
    }
    crate::tablegen::traverse(
        DATA,
        w,
        |p| feature(c, p),
        |_, r, _| Some(tables::is_conversion(r) && !tables::valid_simd_operands(r, w)),
    )
    .unwrap_or(false)
}

// DecodeVCVTD/Q overlap modified-immediate VMOV when imm6 is below 8.
fn conversion_operands(w: u32, q: bool) -> bool {
    let imm = (w >> 16) & 63;
    if imm < 8 {
        (w & 0xf20 != 0xf20) && (!q || w & (1 << 12) == 0)
    } else {
        imm >= 32 && (!q || w & 0x1001 == 0)
    }
}

include!("simd/allocation.rs");

pub(super) fn arm_cps(c: Ctx, w: u32) -> bool {
    crate::tablegen::traverse(
        include_bytes!("simd/ARM32.bin"),
        w,
        |p| feature(c, p),
        |_, r, _| (cps_recipe(r) && scalar_operands(c, w, r)).then_some(()),
    )
    .is_some()
}

fn allocated_scalar(c: Ctx, table: &[u8], w: u32) -> bool {
    crate::tablegen::traverse(
        table,
        w,
        |p| feature(c, p),
        |_, recipe, _| scalar_operands(c, w, recipe).then_some(()),
    )
    .is_some()
}

pub(super) fn thumb16_allocated(c: Ctx, h: u32) -> bool {
    [
        &include_bytes!("simd/Thumb16.bin")[..],
        include_bytes!("simd/Thumb216.bin"),
        include_bytes!("simd/ThumbSBit16.bin"),
    ]
    .into_iter()
    .any(|t| allocated_scalar(c, t, h))
}

/// Generic coprocessor and structure-transfer operand decoding has already
/// run. Keep Unsupported for allocated leaves whose lowering is incomplete.
pub(super) fn arm_allocated(c: Ctx, w: u32) -> bool {
    allocated_scalar(c, include_bytes!("simd/ARM32.bin"), w)
        || vfp_encoding(c, w)
        || [
            DATA,
            DUP,
            V8,
            CRYPTO,
            include_bytes!("simd/NEONLoadStore32.bin"),
        ]
        .into_iter()
        .any(|t| allocated_simd(c, t, w))
}

/// Distinguish unallocated wide Thumb words from selected opcodes whose Rust
/// operand lowering is still missing. Generic coprocessors have already been
/// tried by the caller. The pinned feature set disables custom coprocessors.
pub(super) fn thumb_allocated(c: Ctx, w: u32) -> bool {
    if allocated_scalar(c, include_bytes!("simd/Thumb32.bin"), w)
        || allocated_scalar(c, include_bytes!("simd/Thumb232.bin"), w)
        || vfp_encoding(c, w)
    {
        return true;
    }
    if crate::tablegen::traverse(
        include_bytes!("simd/MVE32.bin"),
        w,
        |p| feature(c, p),
        |op, r, _| tables::valid_mve_regs(op, r, w).then_some(()),
    )
    .is_some()
    {
        return true;
    }
    if w >> 28 == 14 && allocated_simd(c, DUP, w) {
        return true;
    }
    if w >> 24 == 0xf9
        && allocated_simd(
            c,
            include_bytes!("simd/NEONLoadStore32.bin"),
            (w & 0xf0ff_ffff) | 0x0400_0000,
        )
    {
        return true;
    }
    if (w >> 24) & 15 != 15 {
        return false;
    }
    let n = (w & 0xf0ff_ffff) | ((w & 0x1000_0000) >> 4) | 0x1200_0000;
    allocated_simd(c, DATA, n)
        || allocated_simd(c, CRYPTO, n)
        || allocated_simd(c, V8, w & 0xf3ff_ffff)
}
