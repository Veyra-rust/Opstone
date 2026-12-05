//! Materialize TableGen operands and validate register classes.
use super::{classes::*, raw, recipes, Raw};

fn bits(v: u32, start: u8, width: u8) -> u32 {
    (v >> start) & (u32::MAX >> (32 - width))
}
fn sext(v: u32, n: u8) -> i64 {
    ((v << (32 - n)) as i32 >> (32 - n)) as i64
}

pub(super) fn decode(
    word: u32,
    address: u64,
    wide: bool,
    opcode: u16,
    recipe: usize,
) -> Option<(u16, Vec<Raw>)> {
    let mut d = Decoder {
        opcode,
        ops: Vec::new(),
        address,
        wide,
    };
    for &(helper, fields) in *recipes::RECIPES.get(recipe)? {
        let v = if fields.is_empty() {
            word
        } else {
            fields
                .iter()
                .fold(0, |v, &(s, n, to)| v | bits(word, s, n) << to)
        };
        d.apply(helper, v)?;
    }
    Some((d.opcode, d.ops))
}
struct Decoder {
    opcode: u16,
    ops: Vec<Raw>,
    address: u64,
    wide: bool,
}
impl Decoder {
    fn reg(&mut self, class: &[u16], n: u32) -> Option<()> {
        self.ops.push(Raw::Reg(*class.get(n as usize)?));
        Some(())
    }
    fn imm(&mut self, v: i64) {
        self.ops.push(Raw::Imm(v));
    }
    fn reglist(&mut self, v: u32, short: bool) -> Option<()> {
        let (count, ra) = if short {
            (bits(v, 4, 2) + 1, true)
        } else {
            let v = bits(v, 21, 5);
            if v == 0 {
                return None;
            }
            ((v & 15).min(8), v & 16 != 0)
        };
        for i in 0..count {
            self.reg(GPR32, if i == 7 { 30 } else { 16 + i })?;
        }
        if ra {
            self.ops.push(Raw::Reg(REG_RA));
        }
        Some(())
    }
    fn branch(&mut self, h: Helper, v: u32) -> Option<()> {
        use Helper::*;
        let rs = bits(v, 21, 5);
        let rt = bits(v, 16, 5);
        let (uid, read_rs, read_rt) = match h {
            AddiGroupBranch4 | DaddiGroupBranch4 => {
                let (ov, eq, z) = if h == AddiGroupBranch4 {
                    (OP_BOVC, OP_BEQC, OP_BEQZALC)
                } else {
                    (OP_BNVC, OP_BNEC, OP_BNEZALC)
                };
                if rs >= rt {
                    (ov, true, true)
                } else if rs != 0 {
                    (eq, true, true)
                } else {
                    (z, false, true)
                }
            }
            BgtzGroupBranch4 if rt == 0 => (OP_BGTZ, true, false),
            _ if rt == 0 => return None,
            _ => {
                let (z, eq, pair) = match h {
                    BgtzGroupBranch4 => (OP_BGTZALC, OP_BLTZALC, OP_BLTUC),
                    BlezGroupBranch4 => (OP_BLEZALC, OP_BGEZALC, OP_BGEUC),
                    BgtzlGroupBranch4 => (OP_BGTZC, OP_BLTZC, OP_BLTC),
                    BlezlGroupBranch4 => (OP_BLEZC, OP_BGEZC, OP_BGEC),
                    _ => return None,
                };
                if rs == 0 {
                    (z, false, true)
                } else if rs == rt {
                    (eq, false, true)
                } else {
                    (pair, true, true)
                }
            }
        };
        self.opcode = uid;
        if read_rs {
            self.reg(GPR32, rs)?;
        }
        if read_rt {
            self.reg(GPR32, rt)?;
        }
        // These legacy helpers explicitly store the scaled displacement in a uint32_t.
        self.imm((sext(v, 16) * 4) as u32 as i64);
        Some(())
    }
    fn memory(&mut self, h: Helper, v: u32) -> Option<()> {
        use Helper::*;
        let op = raw(self.opcode).0;
        let rt = bits(v, 16, 5);
        let rs = bits(v, 21, 5);
        match h {
            Mem | FMem | FMem2 | FMem3 | Special3LlSc | FMemCop2R6 => {
                if matches!(op, "SC" | "SCD" | "SC_R6" | "SCD_R6") {
                    self.reg(GPR32, rt)?;
                }
                let cl = match h {
                    FMem => FGR64,
                    FMem2 | FMemCop2R6 => COP2,
                    FMem3 => COP3,
                    _ => GPR32,
                };
                self.reg(cl, rt)?;
                self.reg(GPR32, if h == FMemCop2R6 { bits(v, 11, 5) } else { rs })?;
                self.imm(match h {
                    Special3LlSc => sext(v >> 7, 9),
                    FMemCop2R6 => sext(v, 11),
                    _ => sext(v, 16),
                });
            }
            CacheOp | CacheOpMM | CacheOpR6 | SyncI => {
                let (base, hint) = if h == CacheOpMM { (rt, rs) } else { (rs, rt) };
                self.reg(GPR32, base)?;
                self.imm(match h {
                    CacheOpMM => sext(v, 12),
                    CacheOpR6 => bits(v, 7, 9) as i64,
                    _ => sext(v, 16),
                });
                if h != SyncI {
                    self.imm(hint.into());
                }
            }
            MSA128Mem => {
                self.reg(MSA128B, bits(v, 6, 5))?;
                self.reg(GPR32, bits(v, 11, 5))?;
                let scale = match op.rsplit('_').next()? {
                    "B" => 1,
                    "H" => 2,
                    "W" => 4,
                    "D" => 8,
                    _ => return None,
                };
                self.imm(sext(v >> 16, 10) * scale);
            }
            MemMMImm4 => {
                let cl = if op.starts_with('S') {
                    GPRMM16ZERO
                } else {
                    GPRMM16
                };
                self.reg(cl, bits(v, 7, 3))?;
                self.reg(GPRMM16, bits(v, 4, 3))?;
                let n = bits(v, 0, 4) as i64;
                self.imm(match op {
                    "LBU16_MM" if n == 15 => -1,
                    "LHU16_MM" | "SH16_MM" => n * 2,
                    "LW16_MM" | "SW16_MM" => n * 4,
                    _ => n,
                });
            }
            MemMMSPImm5Lsl2 | MemMMGPImm7Lsl2 => {
                let (idx, base, off) = if h == MemMMSPImm5Lsl2 {
                    (bits(v, 5, 5), REG_SP, bits(v, 0, 5))
                } else {
                    (bits(v, 7, 3), REG_GP, bits(v, 0, 7))
                };
                self.reg(GPR32, idx)?;
                self.ops.push(Raw::Reg(base));
                self.imm((off * 4).into());
            }
            MemMMReglistImm4Lsl2 => {
                self.reglist(v, true)?;
                self.ops.push(Raw::Reg(REG_SP));
                self.imm(sext(v, 4) * 4);
            }
            MemMMImm12 | MemMMImm16 => {
                if matches!(op, "SWM32_MM" | "LWM32_MM") {
                    self.reglist(v, false)?;
                } else {
                    self.reg(GPR32, rs)?;
                    if op == "SC_MM" {
                        self.reg(GPR32, rs)?;
                    }
                    if matches!(op, "LWP_MM" | "SWP_MM") {
                        self.ops.push(Raw::Reg(GPR32[rs as usize] + 1));
                    }
                }
                self.reg(GPR32, rt)?;
                self.imm(sext(v, if h == MemMMImm12 { 12 } else { 16 }));
            }
            _ => return None,
        }
        Some(())
    }
    fn apply(&mut self, h: Helper, v: u32) -> Option<()> {
        use Helper::*;
        let cl = match h {
            ACC64DSPRegisterClass => ACC64DSP,
            CCRRegisterClass => CCR,
            CCRegisterClass => CC,
            COP2RegisterClass => COP2,
            DSPRRegisterClass | GPR32RegisterClass => GPR32,
            FCCRegisterClass => FCC,
            FGR32RegisterClass => FGR32,
            FGR64RegisterClass => FGR64,
            FGRCCRegisterClass => FGRCC,
            GPR64RegisterClass => GPR64,
            GPRMM16MovePRegisterClass => GPRMM16MOVEP,
            GPRMM16RegisterClass => GPRMM16,
            HI32DSPRegisterClass => HI32DSP,
            LO32DSPRegisterClass => LO32DSP,
            MSA128BRegisterClass => MSA128B,
            MSA128DRegisterClass => MSA128D,
            MSA128HRegisterClass => MSA128H,
            MSA128WRegisterClass => MSA128W,
            MSACtrlRegisterClass => MSACTRL,
            PtrRegisterClass if self.wide => GPR64,
            PtrRegisterClass => GPR32,
            _ => &[],
        };
        if !cl.is_empty() {
            return self.reg(cl, v);
        }
        let n = match h {
            AFGR64RegisterClass if v % 2 == 0 => return self.reg(AFGR64, v / 2),
            HWRegsRegisterClass if v == 29 => {
                self.ops.push(Raw::Reg(REG_HWR29));
                return Some(());
            }
            CPU16RegsRegisterClass | AFGR64RegisterClass | HWRegsRegisterClass => return None,
            AddiGroupBranch4 | BgtzGroupBranch4 | BgtzlGroupBranch4 | BlezGroupBranch4
            | BlezlGroupBranch4 | DaddiGroupBranch4 => return self.branch(h, v),
            Mem | FMem | FMem2 | FMem3 | FMemCop2R6 | MemMMGPImm7Lsl2 | MemMMImm12 | MemMMImm16
            | MemMMImm4 | MemMMReglistImm4Lsl2 | MemMMSPImm5Lsl2 | MSA128Mem | Special3LlSc
            | SyncI | CacheOp | CacheOpMM | CacheOpR6 => return self.memory(h, v),
            INSVEDF4 => {
                let tag = bits(v, 17, 5);
                let (w, c) = match tag {
                    0..=7 => (4, MSA128B),
                    16..=19 => (3, MSA128H),
                    24..=25 => (2, MSA128W),
                    28 => (1, MSA128D),
                    _ => return None,
                };
                self.reg(c, bits(v, 6, 5))?;
                self.reg(c, bits(v, 6, 5))?;
                self.imm(bits(v, 16, w).into());
                self.reg(c, bits(v, 11, 5))?;
                0
            }
            MovePRegPair => {
                let (a, b) = [
                    (5, 6),
                    (5, 7),
                    (6, 7),
                    (4, 21),
                    (4, 22),
                    (4, 5),
                    (4, 6),
                    (4, 7),
                ][bits(v, 7, 3) as usize];
                self.reg(GPR32, a)?;
                return self.reg(GPR32, b);
            }
            ANDI16Imm => *[
                128, 1, 2, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64, 255, 32768, 65535,
            ]
            .get(v as usize)?,
            Imm => v.into(),
            Addiur2Simm7 => match v {
                0 => 1,
                7 => -1,
                _ => (v * 4).into(),
            },
            LiSimm7 if v == 127 => -1,
            LiSimm7 => v.into(),
            BranchTarget => (self.address.wrapping_add_signed(sext(v, 16) * 4 + 4)) as i64,
            JumpTarget => {
                ((self.address.wrapping_add(4) & !0x0fff_ffff) | u64::from(bits(v, 0, 26) << 2))
                    as i64
            }
            JumpTargetMM => (bits(v, 0, 26) << 1).into(),
            BranchTarget10MM => sext(v, 10) * 2,
            BranchTarget7MM => sext(v, 7) * 2,
            BranchTargetMM => sext(v, 16) * 2,
            BranchTarget21 => sext(v, 21) * 4,
            BranchTarget26 => sext(v, 26) * 4,
            ExtSize | LSAImm => i64::from(v) + 1,
            InsSize => sext((i64::from(v) - self.ops.get(2)?.imm()? + 1) as u32, 16),
            Simm4 => sext(v, 4),
            Simm16 => sext(v, 16),
            Simm18Lsl3 => sext(v, 18) * 8,
            Simm19Lsl2 => sext(v, 19) * 4,
            Simm23Lsl2 => sext(v, 23) * 4,
            Simm9SP => {
                (match v {
                    0 => 256,
                    1 => 257,
                    510 => -258,
                    511 => -257,
                    _ => sext(v, 9),
                }) * 4
            }
            UImm5lsl2 | UImm6Lsl2 => i64::from(v) * 4,
            _ => return None,
        };
        self.imm(n);
        Some(())
    }
}
