use super::*;
const ALU: [(Id, &str); 16] = [
    (Id::AND, "and"),
    (Id::EOR, "eor"),
    (Id::SUB, "sub"),
    (Id::RSB, "rsb"),
    (Id::ADD, "add"),
    (Id::ADC, "adc"),
    (Id::SBC, "sbc"),
    (Id::RSC, "rsc"),
    (Id::TST, "tst"),
    (Id::TEQ, "teq"),
    (Id::CMP, "cmp"),
    (Id::CMN, "cmn"),
    (Id::ORR, "orr"),
    (Id::MOV, "mov"),
    (Id::BIC, "bic"),
    (Id::MVN, "mvn"),
];
pub(super) fn decode(c: Ctx, w: u32) -> Result<Instruction, DecodeError> {
    if let Some(result) = simd_immediate::decode(c, w).or_else(|| vfp::status_transfer(c, w)) {
        return result.map(|i| i.resolve(false));
    }
    if let Some(i) = scalar_extensions::decode(c, w) {
        return i.map(|i| i.resolve(false));
    }
    if let Some(i) = mclass::system_register(c, w) {
        return i.map(|i| i.resolve(false));
    }
    if let Some(i) = system::decode(c, w) {
        return Ok(i.resolve(false));
    }
    if !c.mclass && simd_memory::is_encoding(c, w) {
        return simd_memory::decode(c, w)
            .map(|i| i.resolve(false))
            .ok_or_else(|| c.invalid());
    }
    let group = (w >> 25) & 7;
    let rn = (w >> 16) & 15;
    let rd = (w >> 12) & 15;
    let rm = w & 15;
    let rs = (w >> 8) & 15;
    let load = w & (1 << 20) != 0;
    let i = if group == 5 {
        let inter = w >> 28 == 15;
        let link = w & (1 << 24) != 0;
        let (id, name) = if inter {
            (Id::BLX, "blx")
        } else if link {
            (Id::BL, "bl")
        } else {
            (Id::B, "b")
        };
        let off = signed(
            ((w & 0xffffff) << 2) | if inter { (w >> 23) & 2 } else { 0 },
            26,
        );
        c.direct(
            id,
            name,
            c.address.wrapping_add(8),
            off,
            if inter { Mode::Thumb } else { Mode::Arm },
        )
    } else if w & 0xfc30_f000 == 0xf410_f000 && (w & (1 << 24) != 0 || w & (1 << 22) != 0) {
        let register = w & (1 << 25) != 0;
        if register && w & 16 != 0 {
            return Err(c.invalid());
        }
        let up = w & (1 << 23) != 0;
        let (id, name) = if w & (1 << 24) == 0 {
            (Id::PLI, "pli")
        } else if w & (1 << 22) == 0 {
            (Id::PLDW, "pldw")
        } else {
            (Id::PLD, "pld")
        };
        let offset = if register { 0 } else { (w & 4095) as i32 };
        let mut addr = memory(
            rn,
            register.then_some(rm),
            if up { offset } else { -offset },
            false,
            Access(0),
        );
        if register {
            if let OperandValue::Memory(ref mut m) = addr.value {
                m.subtract = !up;
                m.shift = shifted(w >> 5, (w >> 7) & 31);
            }
        }
        let mut i = c.instruction(id, name, vec![addr]);
        i.zero_displacement = !up && !register;
        i
    } else if w >> 28 == 15 {
        // In the unconditional 011 encoding space register-offset memory
        // hints require bit 4 clear. Scalar DSP uses bit 4 only with a predicate.
        if w & 0xfe00_0010 == 0xf600_0010 || simd::invalid_neon_conversion(c, w) {
            return Err(c.invalid());
        }
        simd::decode(c, w)
            .or_else(|| coprocessor::decode(c, w))
            .ok_or_else(|| {
                if vector_lists::reserved(c, w) {
                    c.invalid()
                } else {
                    c.unsupported("A32 unconditional extension")
                }
            })?
    } else if matches!(w & 0x0fff_fff0, 0x012f_ff10 | 0x012f_ff30) {
        c.exchange(rm, w & 32 != 0)
    } else if w & 0x0fff_ff00 == 0x0320_f000 {
        hint(c, w & 255)
    } else if w & 0x0fff_0ff0 == 0x016f_0f10 {
        c.instruction(Id::CLZ, "clz", vec![reg(rd, WR), reg(rm, RD)])
    } else if w & 0x0ff0_00f0 == 0x0120_0070 {
        if c.cc.is_some() {
            return Err(c.invalid());
        }
        let mut i = c.instruction(Id::BKPT, "bkpt", vec![imm(((w >> 4) & 0xfff0) | rm)]);
        i.flow = Flow::Stop;
        i
    } else if w & 0xfff0_00f0 == 0xe7f0_00f0 {
        let mut i = c.instruction(Id::UDF, "udf", vec![imm(((w >> 4) & 0xfff0) | rm)]);
        i.flow = Flow::Stop;
        i
    } else if w & 0x0fb0_0000 == 0x0300_0000 {
        let top = w & (1 << 22) != 0;
        let mut i = c.instruction(
            if top { Id::MOVT } else { Id::MOVW },
            if top { "movt" } else { "movw" },
            vec![
                reg(rd, if top { RW } else { WR }),
                imm((rn << 12) | (w & 0xfff)),
            ],
        );
        i.writeback = top;
        i
    } else if let Some(i) = media::a32(c, w) {
        i?
    } else if w & 0x0fc0_00f0 == 0x0000_0090 {
        let accum = w & (1 << 21) != 0;
        if !accum && rd != 0 {
            return Err(c.invalid());
        }
        let mut ops = vec![reg(rn, WR), reg(rm, RD), reg(rs, RD)];
        if accum {
            ops.push(reg(rd, RD));
        }
        let mut i = c.instruction(
            if accum { Id::MLA } else { Id::MUL },
            if accum { "mla" } else { "mul" },
            ops,
        );
        if load {
            i.flags(true);
        }
        i
    } else if w & 0x0f80_00f0 == 0x0080_0090 {
        let acc = w & (1 << 21) != 0;
        let pick = (w >> 21) & 3;
        let (id, name) = [
            (Id::UMULL, "umull"),
            (Id::UMLAL, "umlal"),
            (Id::SMULL, "smull"),
            (Id::SMLAL, "smlal"),
        ][pick as usize];
        let rw = if acc { RW } else { WR };
        let mut i = c.instruction(
            id,
            name,
            vec![reg(rd, rw), reg(rn, rw), reg(rm, RD), reg(rs, RD)],
        );
        i.writeback = acc;
        if load {
            i.flags(true);
        }
        i
    } else if group == 0 && w & 0x90 == 0x90 {
        let kind = (w >> 5) & 3;
        let pre = w & (1 << 24) != 0;
        let up = w & (1 << 23) != 0;
        let literal = w & (1 << 22) != 0;
        let write = w & (1 << 21) != 0;
        let wb = !pre || write;
        let unpriv = !pre && write;
        let dual = !load && kind >= 2;
        let (id, name) = match (load, kind, unpriv) {
            (true, 1, false) => (Id::LDRH, "ldrh"),
            (false, 1, false) => (Id::STRH, "strh"),
            (true, 2, false) => (Id::LDRSB, "ldrsb"),
            (true, 3, false) => (Id::LDRSH, "ldrsh"),
            (true, 1, true) => (Id::LDRHT, "ldrht"),
            (false, 1, true) => (Id::STRHT, "strht"),
            (true, 2, true) => (Id::LDRSBT, "ldrsbt"),
            (true, 3, true) => (Id::LDRSHT, "ldrsht"),
            (false, 2, false) => (Id::LDRD, "ldrd"),
            (false, 3, false) => (Id::STRD, "strd"),
            _ => {
                let allocated = crate::tablegen::traverse(
                    include_bytes!("simd/ARM32.bin"),
                    w,
                    |p| simd::feature(c, p),
                    |_, _, _| Some(()),
                )
                .is_some();
                return Err(if allocated {
                    c.unsupported("A32 exclusive transfer")
                } else {
                    c.invalid()
                });
            }
        };
        if (!literal && rs != 0) || (dual && rd == 15) {
            return Err(c.invalid());
        }
        let load = load || id == Id::LDRD;
        let acc = if load && dual && wb {
            RW
        } else if load {
            RD
        } else {
            WR
        };
        let mut addr = memory(
            rn,
            (!literal).then_some(rm),
            if literal {
                (if up { 1 } else { -1 }) * ((rs << 4 | rm) as i32)
            } else {
                0
            },
            !pre,
            acc,
        );
        if let OperandValue::Memory(ref mut m) = addr.value {
            m.subtract = !up && (!literal || m.displacement == 0);
        }
        let mut i = xfer(c, id, name, rd, addr, load, wb);
        if dual {
            i.operands
                .insert(1, reg(rd + 1, if load { WR } else { RD }));
        }
        i
    } else if group == 4 {
        let user_mode = w & (1 << 22) != 0;
        let mode = (w >> 23) & 3;
        let wb = w & (1 << 21) != 0;
        let mask = w as u16;
        let (id, base) = match (load, mode) {
            (false, 0) => (Id::STMDA, "stmda"),
            (true, 0) => (Id::LDMDA, "ldmda"),
            (false, 1) => (Id::STM, "stm"),
            (true, 1) => (Id::LDM, "ldm"),
            (false, 2) => (Id::STMDB, "stmdb"),
            (true, 2) => (Id::LDMDB, "ldmdb"),
            (false, 3) => (Id::STMIB, "stmib"),
            _ => (Id::LDMIB, "ldmib"),
        };
        let stack = !user_mode
            && rn == 13
            && wb
            && mask.count_ones() > 1
            && ((mode == 1 && load) || (mode == 2 && !load));
        let mut i = block(
            c,
            id,
            if stack {
                if load {
                    "pop"
                } else {
                    "push"
                }
            } else {
                base
            },
            rn,
            mask,
            load,
            wb,
        )?;
        i.user_mode_registers = user_mode;
        i
    } else if group == 2 || (group == 3 && w & 16 == 0) {
        let pre = w & (1 << 24) != 0;
        let up = w & (1 << 23) != 0;
        let byte = w & (1 << 22) != 0;
        let wb = w & (1 << 21) != 0;
        let unpriv = !pre && wb;
        let (id, name) = match (load, byte, unpriv) {
            (true, false, false) => (Id::LDR, "ldr"),
            (true, true, false) => (Id::LDRB, "ldrb"),
            (false, false, false) => (Id::STR, "str"),
            (false, true, false) => (Id::STRB, "strb"),
            (true, false, true) => (Id::LDRT, "ldrt"),
            (true, true, true) => (Id::LDRBT, "ldrbt"),
            (false, false, true) => (Id::STRT, "strt"),
            _ => (Id::STRBT, "strbt"),
        };
        let offset = (w & 4095) as i32 * if up { 1 } else { -1 };
        if load && !byte && rn == 13 && !pre && !wb && group == 2 && offset == 4 {
            block(c, id, "pop", 13, 1 << rd, true, true)?
        } else {
            let mut addr = memory(
                rn,
                (group == 3).then_some(rm),
                if group == 2 { offset } else { 0 },
                !pre,
                if load { RD } else { WR },
            );
            if let OperandValue::Memory(ref mut m) = addr.value {
                if group == 2 && offset == 0 {
                    m.subtract = !up && (!pre || !wb);
                }
                if group == 3 {
                    m.subtract = !up;
                    m.shift = shifted(w >> 5, (w >> 7) & 31);
                }
            }
            let mut i = xfer(c, id, name, rd, addr, load, !pre || wb);
            i.zero_displacement = pre && wb && group == 2;
            i
        }
    } else if group <= 1 {
        let code = (w >> 21) & 15;
        let test = (8..12).contains(&code);
        let single = matches!(code, 13 | 15);
        if (test && (!load || rd != 0)) || (single && rn != 0) {
            return Err(c.unsupported("A32 miscellaneous/system"));
        }
        let rot = ((w >> 8) & 15) * 2;
        let value = (w & 255).rotate_right(rot);
        let explicit = group == 1 && (0..rot).step_by(2).any(|n| value.rotate_left(n) < 256);
        let mut arg = if group == 0 {
            reg(rm, RD)
        } else if explicit {
            imm(w & 255)
        } else {
            imm(value as i32)
        };
        if group == 0 {
            arg.shift = if w & 16 == 0 {
                shifted(w >> 5, (w >> 7) & 31)
            } else {
                Some(Shift {
                    kind: [
                        ShiftKind::Lsl,
                        ShiftKind::Lsr,
                        ShiftKind::Asr,
                        ShiftKind::Ror,
                    ][((w >> 5) & 3) as usize],
                    amount: ShiftAmount::Register(gpr(rs)),
                })
            };
        }
        let (id, mut name) = ALU[code as usize];
        let mut args = Vec::with_capacity(3);
        if !test {
            args.push(reg(rd, WR));
        }
        if !single {
            args.push(reg(rn, RD));
        }
        if let Some(sh) = arg.shift.filter(|_| code == 13) {
            if sh.kind == ShiftKind::Rrx {
                arg.shift = None;
            }
            name = match sh.kind {
                ShiftKind::Lsl => "lsl",
                ShiftKind::Lsr => "lsr",
                ShiftKind::Asr => "asr",
                ShiftKind::Ror => "ror",
                ShiftKind::Rrx => "rrx",
                ShiftKind::Uxtw => return Err(c.invalid()),
            };
            args.push(arg);
            if sh.kind != ShiftKind::Rrx {
                args.push(match sh.amount {
                    ShiftAmount::Immediate(v) => imm(v),
                    ShiftAmount::Register(_) => reg(rs, RD),
                });
            }
        } else {
            args.push(arg);
        }
        if explicit {
            args.push(imm(rot));
        }
        let mut i = c.instruction(id, name, args);
        i.decimal_immediates = explicit || (group == 0 && code == 13 && i.operands.len() == 3);
        if group == 1 && code == 13 && rd == 15 && !explicit {
            i.unsigned_immediate_mask = Some(u64::from(u32::MAX));
        }
        if load {
            i.flags(!test);
        }
        if matches!(code, 5..=7) {
            i.read(R::CPSR);
        }
        if code == 13 && rd == 15 && rm == 14 && group == 0 && matches!(w & 0xff0, 0 | 0x60) {
            i.flow = if c.cc.is_some() {
                Flow::Conditional
            } else {
                Flow::Return
            };
        }
        i
    } else if w >> 24 & 15 == 15 {
        let mut i = c.instruction(Id::SVC, "svc", vec![imm(w & 0xff_ffff)]);
        i.flow = Flow::Stop;
        i
    } else if let Some(i) = vfp::decode(c, w)
        .or_else(|| simd::decode(c, w))
        .or_else(|| coprocessor::decode(c, w))
    {
        i
    } else {
        if vector_lists::reserved(c, w) {
            return Err(c.invalid());
        }
        return Err(c.unsupported(if group == 3 {
            "A32 media/DSP"
        } else {
            "A32 coprocessor or floating point"
        }));
    };
    Ok(i.resolve(false))
}
pub(super) fn hint(c: Ctx, n: u32) -> Instruction {
    let name = match n {
        0 => "nop",
        1 => "yield",
        2 => "wfe",
        3 => "wfi",
        4 => "sev",
        5 if c.v8 => "sevl",
        20 => "csdb",
        22 if c.v8 => "clrbhb",
        18 if c.v8 => return c.instruction(Id::TSB, "tsb", vec![]),
        240..=255 => return c.instruction(Id::DBG, "dbg", vec![imm(n & 15)]),
        _ => return c.instruction(Id::HINT, "hint", vec![imm(n)]),
    };
    c.instruction(Id::HINT, name, vec![])
}
