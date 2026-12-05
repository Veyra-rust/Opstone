use super::{data, InstructionId as I, Operand, Register as R};
#[allow(clippy::upper_case_acronyms)]
pub(super) enum Helper {
    GPR,
    GPRC,
    GPRNoX0,
    GPRNoX0X2,
    FPR32,
    FPR64,
    FPR32C,
    FPR64C,
    CLUIImm,
    FRMArg,
    SImm,
    UImm,
    SImmNonZero,
    UImmNonZero,
    SImmAndLsl1,
}
pub(super) type Step = (Helper, u8, &'static [(u8, u8, u8)]);
fn signed(v: u32, n: u8) -> i64 {
    i64::from(((v << (32 - n)) as i32) >> (32 - n))
}
pub(super) fn decode(word: u32, id: I, recipe: usize) -> Option<Vec<Operand>> {
    let mut ops = Vec::with_capacity(5);
    for (op, width, fields) in *data::recipes::RECIPES.get(recipe)? {
        let v = fields.iter().fold(0, |v, &(start, len, shift)| {
            v | (((word >> start) & (u32::MAX >> (32 - len))) << shift)
        });
        let r = v as u8;
        use Helper::*;
        let operand = match op {
            GPR | GPRNoX0 | GPRNoX0X2 | GPRC => {
                if v == 0 && matches!(op, GPRNoX0 | GPRNoX0X2) || v == 2 && matches!(op, GPRNoX0X2)
                {
                    return None;
                }
                Operand::Register(R(R::X0.0 + r + if matches!(op, GPRC) { 8 } else { 0 }))
            }
            FPR32 | FPR64 | FPR32C | FPR64C => {
                let reg = if matches!(op, FPR64 | FPR64C) {
                    R::F0_64
                } else {
                    R::F0_32
                };
                let offset = if matches!(op, FPR64C | FPR32C) { 8 } else { 0 };
                Operand::Register(R(reg.0 + 2 * (r + offset)))
            }
            FRMArg if v <= 4 || v == 7 => Operand::Immediate(i64::from(v)),
            FRMArg => return None,
            CLUIImm => Operand::Immediate(signed(v, 6) & 0xfffff),
            SImmAndLsl1 => Operand::Immediate(signed(v << 1, *width)),
            UImm | SImm | UImmNonZero | SImmNonZero => {
                if v == 0 && matches!(op, UImmNonZero | SImmNonZero) {
                    return None;
                }
                if matches!(
                    id,
                    I::C_LWSP
                        | I::C_SWSP
                        | I::C_LDSP
                        | I::C_SDSP
                        | I::C_FLWSP
                        | I::C_FSWSP
                        | I::C_FLDSP
                        | I::C_FSDSP
                        | I::C_ADDI4SPN
                        | I::C_ADDI16SP
                ) {
                    ops.push(Operand::Register(R::SP));
                    if id == I::C_ADDI16SP {
                        ops.push(Operand::Register(R::SP));
                    }
                }
                Operand::Immediate(if matches!(op, SImm | SImmNonZero) {
                    signed(v, *width)
                } else {
                    v.into()
                })
            }
        };
        ops.push(operand);
    }
    Some(ops)
}
