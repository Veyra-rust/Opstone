//! Typed register classes, split immediates and update-form memory operands.
use super::{classes::*, recipes::RECIPES, writer::OPS, Raw};
pub(super) fn sign(v: u32, b: u8) -> i64 {
    ((v << (32 - b)) as i32 >> (32 - b)) as i64
}
pub(super) fn values(word: u32, op: u16, recipe: usize) -> Option<Vec<Raw>> {
    let mut out = Vec::new();
    for &(h, pieces) in RECIPES[recipe] {
        let v = pieces.iter().fold(0, |v, &(start, width, to)| {
            v | ((word >> start) & (u32::MAX >> (32 - width))) << to
        });
        use Helper::*;
        let regclass = match h {
            CRBITRCRegisterClass => CRBIT,
            CRRCRegisterClass => CR,
            F4RCRegisterClass | F8RCRegisterClass => F,
            G8RCNOX0RegisterClass => G80,
            G8RCRegisterClass => G8,
            GPRCNOR0RegisterClass | PointerLikeRegClass1 => GP0,
            GPRCRegisterClass | SPE4RCRegisterClass | PointerLikeRegClass0 => GP,
            QBRCRegisterClass | QFRCRegisterClass | QSRCRegisterClass => QF,
            SPERCRegisterClass => SPE,
            VFRCRegisterClass => VF,
            VRRCRegisterClass => V,
            VSFRCRegisterClass => VSF,
            VSRCRegisterClass => VS,
            VSSRCRegisterClass => VSS,
            _ => &[],
        };
        let val = match h {
            CRBitMOperand => Raw::Reg(*CR.get(7usize.checked_sub(v.trailing_zeros() as usize)?)?),
            SImm16 => Raw::Imm(sign(v, 16)),
            SImm5 => Raw::Imm(sign(v, 5)),
            MemRIOperands | MemRIXOperands | MemRIX16Operands | SPE2Operands | SPE4Operands
            | SPE8Operands => {
                let (width, shift) = match h {
                    MemRIOperands => (16, 0),
                    MemRIXOperands => (14, 2),
                    MemRIX16Operands => (12, 4),
                    SPE2Operands => (5, 1),
                    SPE4Operands => (5, 2),
                    _ => (5, 3),
                };
                let base = Raw::Reg(*GP0.get((v >> width) as usize)?);
                let disp = (v & ((1 << width) - 1)) << shift;
                let name = OPS[op as usize].0;
                match name {
                    "LBZU" | "LHAU" | "LHZU" | "LWZU" | "LFSU" | "LFDU" | "LDU" => out.push(base),
                    "STBU" | "STHU" | "STWU" | "STFSU" | "STFDU" | "STDU" => out.insert(0, base),
                    _ => (),
                }
                out.extend([
                    Raw::Imm(if width == 5 {
                        i64::from(disp)
                    } else {
                        sign(disp, 16)
                    }),
                    base,
                ]);
                continue;
            }
            _ if !regclass.is_empty() => Raw::Reg(*regclass.get(v as usize)?),
            _ => Raw::Imm(v.into()),
        };
        out.push(val);
    }
    Some(out)
}
