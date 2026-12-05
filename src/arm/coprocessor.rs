//! A32 and T32 generic coprocessor instructions use the same low 28 bits.
use super::*;

fn creg(n: u32) -> Operand {
    Operand {
        value: OperandValue::CImmediate(n.into()),
        ..imm(n)
    }
}

fn cp(n: u32) -> Operand {
    Operand {
        value: OperandValue::PImmediate(n.into()),
        ..imm(n)
    }
}

pub(super) fn option_operand(id: Id, post: bool, writeback: bool) -> bool {
    post && writeback && is_transfer(id)
}

pub(super) fn is_transfer(id: Id) -> bool {
    matches!(
        id,
        Id::LDC | Id::LDCL | Id::LDC2 | Id::LDC2L | Id::STC | Id::STCL | Id::STC2 | Id::STC2L
    )
}

pub(super) fn decode(c: Ctx, word: u32) -> Option<Instruction> {
    let cop = (word >> 8) & 15;
    let alt = word >> 28 == 15;
    let option_form = word & 0x0fa0_0000 == 0x0c80_0000;
    // The reference allows every coprocessor number on A32 unconditional
    // option transfers and on their long Thumb counterparts.
    let open_option = alt && option_form && (c.mode == Mode::Arm || word & (1 << 22) != 0);
    if (matches!(cop, 10 | 11) && !open_option) || c.v8 || simd::vfp_encoding(c, word) {
        return None;
    }
    operands(c, word)
}

pub(super) fn operands(c: Ctx, word: u32) -> Option<Instruction> {
    let cop = (word >> 8) & 15;
    let alt = word >> 28 == 15;
    let load = word & (1 << 20) != 0;
    let rn = word >> 16 & 15;
    let rd = word >> 12 & 15;
    let rm = word & 15;

    let (id, args) = if word & 0x0f00_0000 == 0x0e00_0000 {
        let opc2 = imm(word >> 5 & 7);
        if word & 16 == 0 {
            (
                if alt { Id::CDP2 } else { Id::CDP },
                vec![
                    cp(cop),
                    imm(word >> 20 & 15),
                    creg(rd),
                    creg(rn),
                    creg(rm),
                    opc2,
                ],
            )
        } else {
            let id = match (load, alt) {
                (true, true) => Id::MRC2,
                (true, false) => Id::MRC,
                (false, true) => Id::MCR2,
                (false, false) => Id::MCR,
            };
            let mut rt = reg(rd, if load { WR } else { RD });
            if load && rd == 15 {
                rt.value = OperandValue::Register(R::APSR_NZCV);
            }
            (
                id,
                vec![cp(cop), imm(word >> 21 & 7), rt, creg(rn), creg(rm), opc2],
            )
        }
    } else if word & 0x0fe0_0000 == 0x0c40_0000 {
        let id = match (load, alt) {
            (true, true) => Id::MRRC2,
            (true, false) => Id::MRRC,
            (false, true) => Id::MCRR2,
            (false, false) => Id::MCRR,
        };
        let access = if load { WR } else { RD };
        (
            id,
            vec![
                cp(cop),
                imm(word >> 4 & 15),
                reg(rd, access),
                reg(rn, access),
                creg(rm),
            ],
        )
    } else if word & 0x0e00_0000 == 0x0c00_0000 {
        let pre = word & (1 << 24) != 0;
        let add = word & (1 << 23) != 0;
        let long = word & (1 << 22) != 0;
        let wb = word & (1 << 21) != 0;
        let option = !pre && !wb;
        if option && !add {
            return None;
        }
        let id = match (load, alt, long) {
            (true, false, false) => Id::LDC,
            (true, false, true) => Id::LDCL,
            (true, true, false) => Id::LDC2,
            (true, true, true) => Id::LDC2L,
            (false, false, false) => Id::STC,
            (false, false, true) => Id::STCL,
            (false, true, false) => Id::STC2,
            (false, true, true) => Id::STC2L,
        };
        let raw_offset = (word & 255) as i32;
        let displacement = if option {
            raw_offset
        } else if add {
            raw_offset * 4
        } else {
            -raw_offset * 4
        };
        let mut mem = memory(rn, None, displacement, !pre, if load { RD } else { WR });
        if let OperandValue::Memory(ref mut m) = mem.value {
            m.subtract = !add && raw_offset == 0;
        }
        let mut insn = c.instruction(id, id.name()?, vec![cp(cop), creg(rd), mem]);
        // Capstone reports writeback on the option and pre-indexed update forms.
        insn.writeback = option || (pre && wb);
        return Some(insn);
    } else {
        return None;
    };
    Some(c.instruction(id, id.name()?, args))
}
