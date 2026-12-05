//! Scalar A32/T32 synchronization transfers and Thumb conditional selection.
use super::*;
include!("simd/scalar_extensions.rs");

pub(super) fn is_select(id: Id) -> bool {
    matches!(id, Id::CSEL | Id::CSINC | Id::CSINV | Id::CSNEG)
}

fn select(c: Ctx, w: u32, id: Id) -> Result<Instruction, DecodeError> {
    let rd = (w >> 8) & 15;
    let rn = (w >> 16) & 15;
    let rm = w & 15;
    let cc = ((w >> 4) & 15) as u8;
    if cc >= 14 || rn == 13 || rm == 13 {
        return Err(c.invalid());
    }
    let src = |n| {
        if n == 15 {
            Operand {
                value: OperandValue::Register(R::ZR),
                access: RD,
                shift: None,
            }
        } else {
            reg(n, RD)
        }
    };
    let mut ops = vec![reg(rd, WR)];
    let alias = rn == rm && id != Id::CSEL && rd != 13 && rd != 15;
    let name = if alias {
        match (id, rn == 15) {
            (Id::CSINC, true) => "cset",
            (Id::CSINV, true) => "csetm",
            _ => {
                ops.push(src(rn));
                match id {
                    Id::CSINC => "cinc",
                    Id::CSINV => "cinv",
                    _ => "cneg",
                }
            }
        }
    } else {
        ops.extend([src(rn), src(rm)]);
        id.name().unwrap()
    };
    Ok(Ctx { cc: Some(cc), ..c }.instruction(id, name, ops))
}

pub(super) fn decode(c: Ctx, w: u32) -> Option<Result<Instruction, DecodeError>> {
    let t = c.mode == Mode::Thumb;
    let candidate = if t {
        matches!(
            w >> 20,
            0xe84 | 0xe85 | 0xe8c | 0xe8d | 0xea4 | 0xea5 | 0xf7e | 0xf7f
        ) || w >> 16 == 0xf3de
    } else {
        w >> 28 != 15
            && (w & 0x0f00_00f0 == 0x0100_0090
                || matches!(w & 0x0ff0_00f0, 0x0160_0070 | 0x0140_0070))
    };
    if !candidate {
        return None;
    }
    let table: &[u8] = if t {
        include_bytes!("simd/Thumb232.bin")
    } else {
        include_bytes!("simd/ARM32.bin")
    };
    let id = crate::tablegen::traverse(
        table,
        w,
        |p| simd::feature(c, p),
        |op, _, _| {
            SCALAR
                .binary_search_by_key(&op, |s| s.0)
                .ok()
                .map(|k| SCALAR[k].1)
        },
    )?;
    if is_select(id) {
        return Some(select(c, w, id));
    }
    if id == Id::RRX {
        let mut i = c.instruction(id, "rrx", vec![reg((w >> 8) & 15, WR), reg(w & 15, RD)]);
        i.read(R::CPSR);
        if w & (1 << 20) != 0 {
            i.flags(true);
        }
        return Some(Ok(i));
    }
    if id == Id::HVC {
        let value = if t {
            ((w >> 4) & 0xf000) | (w & 0xfff)
        } else {
            ((w >> 4) & 0xfff0) | (w & 15)
        };
        let mut i = Ctx { cc: None, ..c }.instruction(
            id,
            if t { "hvc.w" } else { "hvc" },
            vec![imm(value)],
        );
        i.flow = Flow::Call;
        return Some(Ok(i));
    }
    if id == Id::SMC {
        let mut i = c.instruction(id, "smc", vec![imm((w >> if t { 16 } else { 0 }) & 15)]);
        if t {
            i.flow = Flow::Call;
            i.read(R::SP);
        }
        return Some(Ok(i));
    }
    if id == Id::UDF {
        let mut i = c.instruction(id, "udf.w", vec![imm((w & 4095) | ((w >> 4) & 0xf000))]);
        i.flow = Flow::Stop;
        return Some(Ok(i));
    }
    if id == Id::SUBS && w & 255 == 0 {
        let mut i = c.instruction(id, "eret", vec![]);
        i.write(R::PC);
        i.flow = Flow::Return;
        return Some(Ok(i));
    }
    if id == Id::SUBS {
        let mut i = c.instruction(id, "subs", vec![reg(15, WR), reg(14, RD), imm(w & 255)]);
        i.flow = Flow::Return;
        return Some(Ok(i));
    }
    let load = matches!(
        id,
        Id::LDA
            | Id::LDAB
            | Id::LDAH
            | Id::LDREX
            | Id::LDREXB
            | Id::LDREXH
            | Id::LDREXD
            | Id::LDAEX
            | Id::LDAEXB
            | Id::LDAEXH
            | Id::LDAEXD
    );
    let plain_store = matches!(id, Id::STL | Id::STLB | Id::STLH);
    let pair = matches!(id, Id::LDREXD | Id::LDAEXD | Id::STREXD | Id::STLEXD);
    let rn = (w >> 16) & 15;
    let rd = (w >> 12) & 15;
    let mut rt = if load || t { rd } else { w & 15 };
    let mut operands = Vec::with_capacity(4);
    if !load && !plain_store {
        let status = if t {
            if id == Id::STREX {
                (w >> 8) & 15
            } else {
                w & 15
            }
        } else {
            rd
        };
        operands.push(reg(status, WR));
    }
    let a = if load { WR } else { RD };
    if pair && !t {
        if rt > 13 {
            return Some(Err(c.invalid()));
        }
        rt &= !1;
    }
    operands.push(reg(rt, a));
    if pair {
        operands.push(reg(if t { (w >> 8) & 15 } else { rt + 1 }, a));
    }
    let offset = if t && matches!(id, Id::LDREX | Id::STREX) {
        ((w & 255) * 4) as i32
    } else {
        0
    };
    let access = if load {
        RD
    } else if !t
        && matches!(
            id,
            Id::SWP | Id::SWPB | Id::STREX | Id::STREXB | Id::STREXH | Id::STREXD
        )
    {
        RW
    } else {
        WR
    };
    operands.push(memory(rn, None, offset, false, access));
    Some(Ok(c.instruction(id, id.name()?, operands)))
}
