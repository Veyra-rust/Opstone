//! Operand transformations shared by the generated TableGen recipes.
//! Derived from Capstone's AArch64Disassembler.c and LLVM's AArch64 disassembler.
use super::{bits, tables, ties, Helper, Method, Raw, RegisterClass};
use Helper::*;
use RegisterClass::{GPR32sp, GPR64common, GPR64sp, FPR128, FPR64, GPR32, GPR64, ZPR};

fn signed(value: u32, width: u32) -> i64 {
    i64::from((value << (32 - width)) as i32 >> (32 - width))
}

fn gpr(wide: bool, sp: bool) -> RegisterClass {
    match (wide, sp) {
        (true, true) => GPR64sp,
        (true, false) => GPR64,
        (false, true) => GPR32sp,
        (false, false) => GPR32,
    }
}

fn valid_logical(encoding: u32) -> bool {
    let imms = encoding & 63;
    let selector = ((encoding >> 12) << 6) | (!imms & 63);
    if selector == 0 {
        return false;
    }
    let mask = (1 << selector.ilog2()) - 1;
    imms & mask != mask
}

pub(super) fn apply(raw: &mut Raw, helper: Helper, value: u32) -> Option<()> {
    match helper {
        Immediate | MatrixTileList | MRSSystemRegister | MSRSystemRegister => raw.imm(value),
        FixedPointScaleImm32 => raw.imm(64 - (value | 32)),
        FixedPointScaleImm64 | VecShiftR64Imm => raw.imm(64 - value),
        VecShiftR32Imm => raw.imm(32 - value),
        VecShiftR16Imm => raw.imm(16 - value),
        VecShiftR8Imm => raw.imm(8 - value),
        VecShiftR64ImmNarrow => raw.imm(64 - (value | 32)),
        VecShiftR32ImmNarrow => raw.imm(32 - (value | 16)),
        VecShiftR16ImmNarrow => raw.imm(16 - (value | 8)),
        VecShiftL64Imm => raw.imm(value & 63),
        VecShiftL32Imm => raw.imm(value & 31),
        VecShiftL16Imm => raw.imm(value & 15),
        VecShiftL8Imm => raw.imm(value & 7),
        Imm8OptLsl_8 | Imm8OptLsl_16 | Imm8OptLsl_32 | Imm8OptLsl_64 => {
            let shift = (value >> 8 & 1) * 8;
            if shift != 0 && helper == Imm8OptLsl_8 {
                return None;
            }
            raw.imm(value & 255);
            raw.imm(shift);
        }
        SImm_4 => raw.imm(signed(value, 4)),
        SImm_5 => raw.imm(signed(value, 5)),
        SImm_6 => raw.imm(signed(value, 6)),
        SImm_8 => raw.imm(signed(value, 8)),
        SImm_9 => raw.imm(signed(value, 9)),
        SVCROp => {
            if !(1..=3).contains(&value) {
                return None;
            }
            raw.imm(value);
        }
        SVEIncDecImm => raw.imm(value + 1),
        // The reference omits the symbolic PCRelLabel16 operand from MCInst.
        PCRelLabel16 => {}
        PCRelLabel19 => raw.imm(signed(value, 19)),
        MemExtend => {
            raw.imm((value >> 1) & 1);
            raw.imm(value & 1);
        }
        SignedLdStInstruction
        | UnsignedLdStInstruction
        | ExclusiveLdStInstruction
        | AuthLoadInstruction
        | PairLdStInstruction
        | PRFMRegInstruction => return load_store(raw, helper, value),
        _ => return instruction(raw, helper, value),
    }
    Some(())
}

fn load_store(raw: &mut Raw, helper: Helper, word: u32) -> Option<()> {
    let rt = bits(word, 0, 5);
    let rn = bits(word, 5, 5);
    let rt2 = bits(word, 10, 5);
    let load = bits(word, 22, 1) != 0;
    let writeback = !ties(raw.opcode).is_empty();
    match helper {
        AuthLoadInstruction => {
            if bits(word, 11, 1) != 0 {
                raw.reg(GPR64sp, rn)?;
                raw.soft_fail |= rt == rn && rn != 31;
            }
            raw.reg(GPR64, rt)?;
            raw.reg(GPR64sp, rn)?;
            raw.imm(signed(bits(word, 22, 1) << 9 | bits(word, 12, 9), 10));
        }
        PRFMRegInstruction => {
            if rt & 24 == 24 {
                return None;
            } // fallback table selects RPRFM
            raw.imm(rt);
            raw.reg(GPR64sp, rn)?;
            raw.reg(gpr(bits(word, 13, 1) != 0, false), bits(word, 16, 5))?;
            raw.imm(bits(word, 15, 1));
            raw.imm(bits(word, 12, 1));
        }
        ExclusiveLdStInstruction => {
            if !load && bits(word, 23, 1) == 0 {
                raw.reg(GPR32, bits(word, 16, 5))?;
            }
            let transfer = tables::transfer(raw.opcode)?;
            raw.apply(transfer, rt)?;
            if bits(word, 21, 1) != 0 {
                raw.apply(transfer, rt2)?;
                raw.soft_fail |= load && rt == rt2;
            }
            raw.reg(GPR64sp, rn)?;
        }
        SignedLdStInstruction | UnsignedLdStInstruction | PairLdStInstruction => {
            let transfer = tables::transfer(raw.opcode)?;
            if writeback {
                raw.reg(GPR64sp, rn)?;
            }
            raw.apply(transfer, rt)?;
            if helper == PairLdStInstruction {
                raw.apply(transfer, rt2)?;
                raw.soft_fail |= load && rt == rt2;
                if matches!(transfer, Method::Reg(GPR32 | GPR64)) {
                    raw.soft_fail |= writeback && rn != 31 && (rt == rn || rt2 == rn);
                }
            }
            raw.reg(GPR64sp, rn)?;
            match helper {
                PairLdStInstruction => raw.imm(signed(bits(word, 15, 7), 7)),
                UnsignedLdStInstruction => raw.imm(bits(word, 10, 12)),
                _ => {
                    raw.imm(signed(bits(word, 12, 9), 9));
                    let indexed = bits(word, 10, 2) != 0;
                    raw.soft_fail |=
                        load && indexed && bits(word, 26, 1) == 0 && rn != 31 && rn == rt;
                }
            }
        }
        _ => unreachable!(),
    }
    Some(())
}

fn instruction(raw: &mut Raw, helper: Helper, word: u32) -> Option<()> {
    let rd = bits(word, 0, 5);
    let rn = bits(word, 5, 5);
    let rm = bits(word, 16, 5);
    let wide = bits(word, 31, 1) != 0;
    let flags = bits(word, 29, 1) != 0;
    let reg = gpr(wide, false);
    match helper {
        AddSubImmShift => {
            let shift = bits(word, 22, 2);
            if shift > 1 {
                return None;
            }
            raw.reg(gpr(wide, !flags), rd)?;
            raw.reg(gpr(wide, true), rn)?;
            raw.imm(bits(word, 10, 12));
            raw.imm(shift * 12);
        }
        AddSubERegInstruction => {
            let extend = bits(word, 10, 6);
            if extend & 7 > 4 {
                return None;
            }
            raw.reg(gpr(wide, !flags), rd)?;
            raw.reg(gpr(wide, true), rn)?;
            raw.reg(gpr(wide && (extend >> 3 & 3 == 3), false), rm)?;
            raw.imm(extend);
        }
        ThreeAddrSRegInstruction => {
            let kind = bits(word, 22, 2);
            let shift = bits(word, 10, 6);
            if (kind == 3 && bits(word, 24, 1) != 0) || (!wide && shift >= 32) {
                return None;
            }
            for value in [rd, rn, rm] {
                raw.reg(reg, value)?;
            }
            raw.imm(kind << 6 | shift);
        }
        MoveImmInstruction => {
            let shift = bits(word, 21, 2) * 16;
            if !wide && shift >= 32 {
                return None;
            }
            raw.reg(reg, rd)?;
            if bits(word, 29, 2) == 3 {
                raw.reg(reg, rd)?;
            }
            raw.imm(bits(word, 5, 16));
            raw.imm(shift);
        }
        LogicalImmInstruction => {
            let imm = bits(word, 10, if wide { 13 } else { 12 });
            if !valid_logical(imm) {
                return None;
            }
            raw.reg(gpr(wide, bits(word, 29, 2) != 3), rd)?;
            raw.reg(reg, rn)?;
            raw.imm(imm);
        }
        SVELogicalImmInstruction => {
            let imm = bits(word, 5, 13);
            if !valid_logical(imm) {
                return None;
            }
            raw.reg(ZPR, rd)?;
            if raw.opcode != tables::DUPM_ZI {
                raw.reg(ZPR, rd)?;
            }
            raw.imm(imm);
        }
        ModImmInstruction | ModImmTiedInstruction => {
            let cmode = bits(word, 12, 4);
            raw.reg(
                if raw.opcode == tables::MOVID {
                    FPR64
                } else {
                    FPR128
                },
                rd,
            )?;
            if helper == ModImmTiedInstruction {
                raw.reg(FPR128, rd)?;
            }
            raw.imm(bits(word, 16, 3) << 5 | rn);
            match raw.opcode {
                tables::MOVIV4I16
                | tables::MOVIV8I16
                | tables::MVNIV4I16
                | tables::MVNIV8I16
                | tables::MOVIV2I32
                | tables::MOVIV4I32
                | tables::MVNIV2I32
                | tables::MVNIV4I32 => raw.imm((cmode & 6) << 2),
                tables::MOVIV2S_MSL
                | tables::MOVIV4S_MSL
                | tables::MVNIV2S_MSL
                | tables::MVNIV4S_MSL => raw.imm(if cmode & 1 != 0 { 0x110 } else { 0x108 }),
                _ if helper == ModImmTiedInstruction => raw.imm((cmode & 6) << 2),
                _ => {}
            }
        }
        FMOVLaneInstruction => {
            let to_vector = bits(word, 16, 1) != 0;
            raw.reg(if to_vector { FPR128 } else { GPR64 }, rd)?;
            raw.reg(if to_vector { GPR64 } else { FPR128 }, rn)?;
            raw.imm(1);
        }
        AdrInstruction => {
            raw.reg(GPR64, rd)?;
            raw.imm(signed(bits(word, 5, 19) << 2 | bits(word, 29, 2), 21));
        }
        UnconditionalBranch => raw.imm(signed(bits(word, 0, 26), 26)),
        TestAndBranch => {
            raw.reg(reg, rd)?;
            raw.imm(bits(word, 31, 1) << 5 | bits(word, 19, 5));
            raw.imm(signed(bits(word, 5, 14), 14));
        }
        SyspXzrInstruction => {
            if rd != 31 {
                return None;
            }
            raw.imm(bits(word, 16, 3));
            raw.imm(bits(word, 12, 4));
            raw.imm(bits(word, 8, 4));
            raw.imm(bits(word, 5, 3));
            raw.reg(GPR64, rd)?;
        }
        SystemPStateImm0_15Instruction | SystemPStateImm0_1Instruction => {
            let mut field = bits(word, 16, 3) << 3 | bits(word, 5, 3);
            let imm = if helper == SystemPStateImm0_1Instruction {
                field |= bits(word, 9, 3) << 6;
                if !matches!(field, 8 | 0x48) {
                    return None;
                }
                bits(word, 8, 1)
            } else {
                if !matches!(field, 0x1f | 0x1e | 0x1a | 4 | 5 | 0x19 | 0x1c | 3) {
                    return None;
                }
                bits(word, 8, 4)
            };
            raw.imm(field);
            raw.imm(imm);
        }
        CPYMemOpInstruction | SETMemOpInstruction => {
            if rd == rm || rd == rn || rm == rn {
                return None;
            }
            for _ in 0..2 {
                raw.reg(GPR64common, rd)?;
                if helper == CPYMemOpInstruction {
                    raw.reg(GPR64common, rm)?;
                }
                raw.reg(GPR64, rn)?;
            }
            if helper == SETMemOpInstruction {
                raw.reg(GPR64, rm)?;
            }
        }
        _ => unreachable!("expected whole-instruction helper"),
    }
    Some(())
}
