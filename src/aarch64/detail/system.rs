//! Semantic values used by Capstone's system operand mapping.
//! Numeric discriminants below come from the pinned public aarch64_op_type enum.
use super::{raw_imm, sys, Method, Piece, Raw, Value};
use crate::aarch64::writer::logical;

const SYSTEM_REGISTER: u8 = 41;
const SYSTEM_IMMEDIATE: u8 = 42;
const SYSTEM_ALIAS: u8 = 43;

/// Some immediate and named display operands have a distinct detail type, or
/// print a narrowed value while the detail record keeps the whole register mask.
pub(super) fn operand(
    method: Option<Method>,
    mnemonic: &str,
    n: i64,
    piece: &Piece,
    raw: &Raw,
    index: usize,
) -> Option<Value> {
    use Method::*;
    if let Piece::Named { .. } = piece {
        let manual = match mnemonic {
            "at" => Some(sys(SYSTEM_ALIAS, 21, n)),
            "dc" => Some(sys(SYSTEM_ALIAS, 23, n)),
            "tlbi" | "tlbip" => Some(sys(SYSTEM_REGISTER, 37, n)),
            "ic" => Some(sys(SYSTEM_REGISTER, 38, n)),
            _ => None,
        };
        if manual.is_some() {
            return manual;
        }
    }
    let named = matches!(piece, Piece::Named { .. });
    Some(match method? {
        MRSSystemRegister => sys(SYSTEM_REGISTER, 17, n),
        MSRSystemRegister => sys(SYSTEM_REGISTER, 18, n),
        SVCROp => sys(SYSTEM_ALIAS, 20, n),
        BarrierOption => {
            let subtype = match mnemonic {
                "isb" => 24,
                "tsb" => 25,
                _ => 22,
            };
            sys(SYSTEM_ALIAS, subtype, n)
        }
        PrefetchOp(sve) if named => sys(SYSTEM_ALIAS, if sve == 0 { 26 } else { 27 }, n),
        PrefetchOp(_) => Value::Immediate(n),
        RPRFMOperand => sys(SYSTEM_ALIAS, 26, n),
        SystemPStateField if named => {
            let narrow = matches!(
                piece,
                Piece::Named {
                    name: "ALLINT" | "PM",
                    ..
                }
            );
            sys(SYSTEM_ALIAS, if narrow { 30 } else { 29 }, n)
        }
        PSBHintOp => sys(SYSTEM_ALIAS, 31, n),
        BTIHintOp => sys(SYSTEM_ALIAS, 32, n),
        SVEPattern if named => sys(SYSTEM_ALIAS, 33, n),
        SVEVecLenSpecifier => sys(SYSTEM_ALIAS, 34, n),
        BarriernXSOption => sys(SYSTEM_IMMEDIATE, 39, n),
        ExactFPImm(zero, one) => {
            let half_units = if raw_imm(raw, index)? == 0 { zero } else { one };
            // The four values represent 0, 0.5, 1 and 2 in the public enum.
            sys(SYSTEM_IMMEDIATE, 40, i64::from(half_units.min(3)))
        }
        AppleSysBarrierOption => Value::Immediate(n),
        SysCROperand => Value::CImmediate(n),
        SVELogicalImm(_, _) => Value::Immediate(logical(raw_imm(raw, index)?, 64)? as i64),
        _ => return None,
    })
}

impl super::Detail {
    /// Handwritten SYS printers populate selected fields even in real-detail
    /// mode. SYSP's register-pair printer honors the alias-detail switch.
    pub(in crate::aarch64) fn prepend_real_system_alias(&mut self, layout: &super::Layout) {
        use super::{Access, Operand, Register};
        if !matches!(
            layout.mnemonic,
            "at" | "dc" | "ic" | "tlbi" | "tlbip" | "cfp" | "dvp" | "cpp" | "cosp"
        ) {
            return;
        }
        let mut prefix = Vec::new();
        for piece in &layout.pieces {
            match piece {
                Piece::Named { value, .. } => {
                    let item = match layout.mnemonic {
                        "at" => sys(SYSTEM_ALIAS, 21, *value),
                        "dc" => sys(SYSTEM_ALIAS, 23, *value),
                        "ic" => sys(SYSTEM_REGISTER, 38, *value),
                        "tlbi" | "tlbip" => sys(SYSTEM_REGISTER, 37, *value),
                        _ => continue,
                    };
                    prefix.push(Operand::new(item, Access(0)));
                }
                Piece::Reg { id, .. } if layout.mnemonic != "tlbip" => {
                    prefix.push(Operand::new(Value::Register(Register(*id)), Access::READ));
                }
                _ => {}
            }
        }
        self.operands.splice(0..0, prefix);
    }
}
