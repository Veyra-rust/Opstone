//! Barrier, hint and execution-state instructions shared by A32 and T32.
use super::*;

fn sync(c: Ctx, id: Id, option: u32) -> Instruction {
    if id == Id::DSB && matches!(option, 0 | 4) {
        return c.instruction(id, if option == 0 { "ssbb" } else { "pssbb" }, vec![]);
    }
    let name = match option {
        15 => Some("sy"),
        _ if id == Id::ISB => None,
        1 if c.v8 => Some("oshld"),
        2 => Some("oshst"),
        3 => Some("osh"),
        5 if c.v8 => Some("nshld"),
        6 => Some("nshst"),
        7 => Some("nsh"),
        9 if c.v8 => Some("ishld"),
        10 => Some("ishst"),
        11 => Some("ish"),
        13 if c.v8 => Some("ld"),
        14 => Some("st"),
        _ => None,
    };
    let mut i = c.instruction(id, id.name().unwrap(), vec![]);
    i.barrier = Some(Barrier {
        option: option as u8,
        name,
    });
    i
}
fn cps(c: Ctx, imod: u32, mode_bit: bool, mask: u32, mode: u32) -> Option<Instruction> {
    if imod == 1
        || (c.mode == Mode::Thumb
            && ((imod == 0 && (!mode_bit || mask != 0)) || (!mode_bit && mode != 0)))
    {
        return None;
    }
    let name = match imod {
        2 => "cpsie",
        3 => "cpsid",
        _ => "cps",
    };
    let mut i = c.instruction(
        Id::CPS,
        name,
        if mode_bit || imod == 0 {
            vec![imm(mode)]
        } else {
            vec![]
        },
    );
    if imod >= 2 {
        i.cps_flags = Some(mask as u8);
    }
    if !mode_bit && c.mode == Mode::Thumb {
        i.mnemonic.push_str(".w");
    }
    Some(i)
}
fn status(c: Ctx, w: u32) -> Option<Instruction> {
    let thumb = c.mode == Mode::Thumb;
    if c.mclass || (!thumb && w >> 28 == 15) {
        return None;
    }
    let saved = if thumb {
        w & (1 << 20) != 0
    } else {
        w & (1 << 22) != 0
    };
    if (!thumb && w & 0x0fbf_0fff == 0x010f_0000) || (thumb && w & 0xffef_f0ff == 0xf3ef_8000) {
        let rd = if thumb { (w >> 8) & 15 } else { (w >> 12) & 15 };
        return Some(c.instruction(
            Id::MRS,
            "mrs",
            vec![
                reg(rd, WR),
                Operand {
                    value: OperandValue::Register(if saved { R::SPSR } else { R::APSR }),
                    access: RD,
                    shift: None,
                },
            ],
        ));
    }
    let msr = if thumb {
        w & 0xffe0_f0ff == 0xf380_8000
    } else {
        w & 0x0fb0_fff0 == 0x0120_f000 || w & 0x0fb0_f000 == 0x0320_f000
    };
    if !msr {
        return None;
    }
    let mask = (if thumb { w >> 8 } else { w >> 16 }) as u8 & 15;
    if mask == 0 {
        return None;
    }
    let r = if saved {
        R::SPSR
    } else if matches!(mask, 4 | 8 | 12) {
        R::APSR
    } else {
        R::CPSR
    };
    let mut args = vec![Operand {
        value: OperandValue::StatusRegisterMask { register: r, mask },
        access: WR,
        shift: None,
    }];
    let mut explicit = false;
    if !thumb && w & (1 << 25) != 0 {
        let rot = (w >> 7) & 30;
        let bits = w & 255;
        let value = bits.rotate_right(rot);
        explicit = (0..rot).step_by(2).any(|n| value.rotate_left(n) < 256);
        if explicit {
            args.extend([imm(bits), imm(rot)]);
        } else {
            args.push(imm(value as i32));
        }
    } else {
        args.push(reg(if thumb { (w >> 16) & 15 } else { w & 15 }, RD));
    }
    let mut i = c.instruction(Id::MSR, "msr", args);
    i.decimal_immediates = explicit;
    if !explicit {
        i.unsigned_immediate_mask = Some(u64::from(u32::MAX));
    }
    i.flags(false);
    Some(i)
}
fn srs(c: Ctx, w: u32) -> Option<Instruction> {
    let id = match c.mode {
        Mode::Arm if w & 0xfe5f_ffe0 == 0xf84d_0500 => {
            [Id::SRSDA, Id::SRSIA, Id::SRSDB, Id::SRSIB][((w >> 23) & 3) as usize]
        }
        Mode::Thumb if !c.mclass => match w & 0xffdf_ffe0 {
            0xe80d_c000 => Id::SRSDB,
            0xe98d_c000 => Id::SRSIA,
            _ => return None,
        },
        _ => return None,
    };
    let update = w & (1 << 21) != 0;
    let mut operands = Vec::with_capacity(2);
    if c.mode == Mode::Thumb {
        operands.push(reg(13, if update { RW } else { WR }));
    }
    operands.push(imm(w & 31));
    let mut i = c.instruction(id, id.name()?, operands);
    i.base_bang = update;
    Some(i)
}

fn rfe(c: Ctx, w: u32) -> Option<Instruction> {
    let rn = (w >> 16) & 15;
    let update = w & (1 << 21) != 0;
    if c.mode == Mode::Thumb {
        let id = match w & 0xffd0_ffff {
            0xe810_c000 if !c.mclass => Id::RFEDB,
            0xe990_c000 if !c.mclass => Id::RFEIA,
            _ => return None,
        };
        let mut i = c.instruction(id, id.name()?, vec![reg(rn, RD)]);
        i.base_bang = update;
        i.write(R::PC);
        i.flow = if c.cc.is_some() {
            Flow::Conditional
        } else {
            Flow::Return
        };
        return Some(i);
    }
    if w & 0xfe50_0000 != 0xf810_0000 || (w & 0xffff != 0xa00 && !update) {
        return None;
    }
    let mode = ((w >> 23) & 3) as usize;
    let id = [Id::RFEDA, Id::RFEIA, Id::RFEDB, Id::RFEIB][mode];
    let mut addr = memory(rn, None, 0, false, RD);
    if w & 0xffff != 0xa00 {
        // The pinned LDM-with-writeback decoder also accepts these words. Its
        // synthetic mode immediate occupies the memory base register slot.
        if let OperandValue::Memory(ref mut m) = addr.value {
            m.base = [R::CPSR, R::APSR, R::FPCXTNS, R::APSR_NZCV][mode];
        }
    }
    let mut i = c.instruction(id, id.name()?, vec![addr]);
    i.writeback = update;
    Some(i)
}

pub(super) fn decode(c: Ctx, w: u32) -> Option<Instruction> {
    if let Some(i) = srs(c, w).or_else(|| rfe(c, w)) {
        return Some(i);
    }
    let thumb = c.mode == Mode::Thumb;
    if let Some(i) = status(c, w) {
        return Some(i);
    }
    let sync_op = if thumb { 0xf3bf_8f00 } else { 0xf57f_f000 };
    if w & !255 == sync_op {
        return Some(match (w >> 4) & 15 {
            4 => sync(c, Id::DSB, w & 15),
            5 => sync(c, Id::DMB, w & 15),
            6 => sync(c, Id::ISB, w & 15),
            7 if w & 15 == 0 => c.instruction(Id::SB, "sb", vec![]),
            1 if !thumb && w & 15 == 15 => c.instruction(Id::CLREX, "clrex", vec![]),
            2 if thumb && w & 15 == 15 => c.instruction(Id::CLREX, "clrex", vec![]),
            _ => return None,
        });
    }
    if thumb && w & !255 == 0xf3af_8000 {
        let n = w & 255;
        let id = match n {
            13 => Some(Id::PACBTI),
            15 => Some(Id::BTI),
            29 => Some(Id::PAC),
            45 => Some(Id::AUT),
            _ => None,
        };
        if let Some(id) = id {
            let mut i = c.instruction(id, id.name().unwrap(), vec![]);
            if id != Id::BTI {
                if id == Id::AUT {
                    i.read(R::R12);
                } else {
                    i.write(R::R12);
                }
                i.read(R::LR);
                i.read(R::SP);
            }
            return Some(i);
        }
        let mut i = a32::hint(c, n);
        if i.id == Id::HINT && !matches!(i.mnemonic(), "csdb" | "clrbhb") {
            i.mnemonic.push_str(".w");
        }
        return Some(i);
    }
    if thumb && w & 0xffff_f800 == 0xf3af_8000 && !c.mclass {
        return cps(c, (w >> 9) & 3, w & 256 != 0, (w >> 5) & 7, w & 31);
    }
    if !thumb && w >> 20 == 0xf10 && simd::arm_cps(c, w) {
        return cps(c, (w >> 18) & 3, w & (1 << 17) != 0, (w >> 6) & 7, w & 31);
    }
    if !thumb && w & !512 == 0xf101_0000 {
        let end = if w & 512 == 0 {
            Endian::Little
        } else {
            Endian::Big
        };
        return Some(c.instruction(
            Id::SETEND,
            "setend",
            vec![Operand {
                value: OperandValue::SetEndian(end),
                access: Access(0),
                shift: None,
            }],
        ));
    }
    if (!thumb && w & 0x0fff_fff0 == 0x012f_ff20 && w >> 28 != 15)
        || (thumb && w & 0xfff0_ffff == 0xf3c0_8f00)
    {
        let mut i = c.instruction(
            Id::BXJ,
            "bxj",
            vec![reg(if thumb { (w >> 16) & 15 } else { w & 15 }, RD)],
        );
        i.flow = c.jump();
        return Some(i);
    }
    None
}
