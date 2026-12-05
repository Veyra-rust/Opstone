use super::*;

pub(super) fn decode(mut c: Ctx, h: u32) -> Result<Instruction, DecodeError> {
    let rd = h & 7;
    let rn = (h >> 3) & 7;
    let rm = (h >> 6) & 7;
    let small = (h >> 8) & 7;
    let implicit_flags = c.cc.is_none();
    let i = match h >> 11 {
        op @ 0..=2 => {
            let n = (h >> 6) & 31;
            let mut i = if op == 0 && n == 0 {
                c.instruction(Id::MOVS, "mov", vec![reg(rd, WR), reg(rn, RD)])
            } else {
                let (id, name) =
                    [(Id::LSL, "lsl"), (Id::LSR, "lsr"), (Id::ASR, "asr")][op as usize];
                c.instruction(
                    id,
                    name,
                    vec![reg(rd, WR), reg(rn, RD), imm(if n == 0 { 32 } else { n })],
                )
            };
            if implicit_flags {
                i.flags(true);
            }
            i
        }
        3 => {
            let sub = h & 512 != 0;
            let rhs = if h & 1024 != 0 { imm(rm) } else { reg(rm, RD) };
            let mut i = c.instruction(
                if sub { Id::SUB } else { Id::ADD },
                if sub { "sub" } else { "add" },
                vec![reg(rd, WR), reg(rn, RD), rhs],
            );
            if implicit_flags {
                i.flags(true);
            }
            i
        }
        op @ 4..=7 => {
            let (id, name) = [
                (Id::MOV, "mov"),
                (Id::CMP, "cmp"),
                (Id::ADD, "add"),
                (Id::SUB, "sub"),
            ][op as usize - 4];
            let mut i = c.instruction(
                id,
                name,
                vec![
                    reg(
                        small,
                        match op {
                            4 => WR,
                            5 => RD,
                            _ => RW,
                        },
                    ),
                    imm(h & 255),
                ],
            );
            i.writeback = op >= 6;
            if op == 5 || implicit_flags {
                i.flags(op != 5);
            }
            i
        }
        8 if h & 1024 == 0 => {
            let k = (h >> 6) & 15;
            let (id, name) = [
                (Id::AND, "and"),
                (Id::EOR, "eor"),
                (Id::LSL, "lsl"),
                (Id::LSR, "lsr"),
                (Id::ASR, "asr"),
                (Id::ADC, "adc"),
                (Id::SBC, "sbc"),
                (Id::ROR, "ror"),
                (Id::TST, "tst"),
                (Id::RSB, "rsb"),
                (Id::CMP, "cmp"),
                (Id::CMN, "cmn"),
                (Id::ORR, "orr"),
                (Id::MUL, "mul"),
                (Id::BIC, "bic"),
                (Id::MVN, "mvn"),
            ][k as usize];
            let test = matches!(k, 8 | 10 | 11);
            let acc = if test {
                RD
            } else if matches!(k, 9 | 15) {
                WR
            } else {
                RW
            };
            let mut ops = vec![reg(rd, acc), reg(rn, RD)];
            if k == 9 {
                ops.push(imm(0));
            }
            if k == 13 {
                ops.push(reg(rd, RW));
            }
            let mut i = c.instruction(id, name, ops);
            i.writeback = acc == RW;
            if test || implicit_flags {
                i.flags(!test);
            }
            if k == 5 || k == 6 {
                i.read(R::CPSR);
            }
            i
        }
        8 => {
            let k = (h >> 8) & 3;
            let dst = rd | ((h >> 4) & 8);
            let src = (h >> 3) & 15;
            if k == 0 && src == 13 {
                c.instruction(
                    Id::ADD,
                    "add",
                    vec![reg(dst, WR), reg(13, RD), reg(dst, RD)],
                )
            } else if k == 3 {
                let link = h & 128 != 0;
                let nonsecure = rd & 4 != 0;
                if link && !nonsecure && rd != 0 {
                    return Err(c.invalid());
                }
                let mut i = c.exchange(src, link);
                if nonsecure {
                    i.id = if link { Id::BLXNS } else { Id::BXNS };
                    i.mnemonic = i.id.name().unwrap().into();
                }
                i
            } else {
                let (id, name) = [(Id::ADD, "add"), (Id::CMP, "cmp"), (Id::MOV, "mov")][k as usize];
                let mut i = c.instruction(
                    id,
                    name,
                    vec![reg(dst, [RW, RD, WR][k as usize]), reg(src, RD)],
                );
                if k == 1 {
                    i.flags(false);
                }
                i.writeback = k == 0;
                i
            }
        }
        9 => {
            let mut i = xfer(
                c,
                Id::LDR,
                "ldr",
                small,
                memory(15, None, ((h & 255) * 4) as i32, false, RD),
                true,
                false,
            );
            i.zero_displacement = true;
            i
        }
        10 | 11 => {
            let k = (h >> 9) & 7;
            let load = k >= 3;
            let (id, name) = [
                (Id::STR, "str"),
                (Id::STRH, "strh"),
                (Id::STRB, "strb"),
                (Id::LDRSB, "ldrsb"),
                (Id::LDR, "ldr"),
                (Id::LDRH, "ldrh"),
                (Id::LDRB, "ldrb"),
                (Id::LDRSH, "ldrsh"),
            ][k as usize];
            xfer(
                c,
                id,
                name,
                rd,
                memory(rn, Some(rm), 0, false, if load { RD } else { RW }),
                load,
                false,
            )
        }
        op @ 12..=17 => {
            let load = op & 1 != 0;
            let (id, name, scale) = [
                (Id::STR, "str", 4),
                (Id::LDR, "ldr", 4),
                (Id::STRB, "strb", 1),
                (Id::LDRB, "ldrb", 1),
                (Id::STRH, "strh", 2),
                (Id::LDRH, "ldrh", 2),
            ][op as usize - 12];
            xfer(
                c,
                id,
                name,
                rd,
                memory(
                    rn,
                    None,
                    (((h >> 6) & 31) * scale) as i32,
                    false,
                    if load { RD } else { RW },
                ),
                load,
                false,
            )
        }
        op @ 18..=19 => {
            let load = op == 19;
            xfer(
                c,
                if load { Id::LDR } else { Id::STR },
                if load { "ldr" } else { "str" },
                small,
                memory(
                    13,
                    None,
                    ((h & 255) * 4) as i32,
                    false,
                    if load { RD } else { WR },
                ),
                load,
                false,
            )
        }
        20 => c.instruction(Id::ADR, "adr", vec![reg(small, WR), imm((h & 255) * 4)]),
        21 => c.instruction(
            Id::ADD,
            "add",
            vec![reg(small, WR), reg(13, RD), imm((h & 255) * 4)],
        ),
        22 if h & 0xfff7 == 0xb650 && !c.mclass => {
            let endian = if h & 8 == 0 {
                Endian::Little
            } else {
                Endian::Big
            };
            c.instruction(
                Id::SETEND,
                "setend",
                vec![Operand {
                    value: OperandValue::SetEndian(endian),
                    access: Access(0),
                    shift: None,
                }],
            )
        }
        22 if h & 0xffe8 == 0xb660 => {
            let mut i = c.instruction(Id::CPS, if h & 16 == 0 { "cpsie" } else { "cpsid" }, vec![]);
            i.cps_flags = Some((h & 7) as u8);
            i
        }
        22 | 23 if h & 0xff00 == 0xb000 => {
            let sub = h & 128 != 0;
            let mut i = c.instruction(
                if sub { Id::SUB } else { Id::ADD },
                if sub { "sub" } else { "add" },
                vec![reg(13, RW), imm((h & 127) * 4)],
            );
            i.writeback = true;
            i
        }
        22 | 23 if h & 0xf500 == 0xb100 => {
            let nz = h & 2048 != 0;
            let dest = relative(
                c.address.wrapping_add(4),
                (((h >> 3) & 31) * 2 + ((h >> 3) & 64)) as i32,
            );
            let mut i = c.instruction(
                if nz { Id::CBNZ } else { Id::CBZ },
                if nz { "cbnz" } else { "cbz" },
                vec![reg(rd, RD), imm(dest as i64)],
            );
            i.branch(Flow::Conditional, Some(dest), Some(Mode::Thumb));
            i
        }
        22 | 23 if h & 0xfe00 == 0xb400 || h & 0xfe00 == 0xbc00 => {
            let load = h & 2048 != 0;
            let mask = (h & 255) as u16
                | if h & 256 != 0 {
                    1 << if load { 15 } else { 14 }
                } else {
                    0
                };
            let mut i = block(
                c,
                if load { Id::POP } else { Id::PUSH },
                if load { "pop" } else { "push" },
                13,
                mask,
                load,
                true,
            )?;
            // T16's implicit stack adjustment is carried in register access.
            i.writeback = false;
            i
        }
        22 | 23 if h & 0xff00 == 0xb200 || h & 0xff00 == 0xba00 => {
            let k = (h >> 6) & 3;
            let (id, name) = if h & 2048 == 0 {
                [
                    (Id::SXTH, "sxth"),
                    (Id::SXTB, "sxtb"),
                    (Id::UXTH, "uxth"),
                    (Id::UXTB, "uxtb"),
                ][k as usize]
            } else {
                match k {
                    0 => (Id::REV, "rev"),
                    1 => (Id::REV16, "rev16"),
                    3 => (Id::REVSH, "revsh"),
                    _ => return Err(c.invalid()),
                }
            };
            c.instruction(id, name, vec![reg(rd, WR), reg(rn, RD)])
        }
        23 if h & 0xff00 == 0xbe00 => {
            let mut i = c.instruction(Id::BKPT, "bkpt", vec![imm(h & 255)]);
            i.flow = Flow::Stop;
            i
        }
        23 if h & 0xff00 == 0xbf00 => {
            if h & 15 == 0 {
                a32::hint(c, (h >> 4) & 15)
            } else {
                let encoding = it_encoding(h);
                let first = encoding >> 4;
                if c.cc.is_some() {
                    return Err(c.invalid());
                }
                c.cc = Some(first);
                let mut name = String::from("it");
                let mut state = advance(encoding);
                while state != 0 {
                    name.push(if state >> 4 == first { 't' } else { 'e' });
                    state = advance(state);
                }
                let mut i = c.instruction(Id::IT, &name, vec![]);
                // The pinned detail mapper applies the low condition bit a
                // second time to the mask normalized by its IT decoder.
                let suffix = &name[2..];
                let invert = if first & 1 != 0 {
                    (2u8 << suffix.len()) - 2
                } else {
                    0
                };
                i.predicate_mask = Some(mve::mask_detail(suffix) ^ invert);
                i.write(R::ITSTATE);
                i
            }
        }
        op @ 24..=25 => {
            let load = op == 25;
            let mask = (h & 255) as u16;
            block(
                c,
                if load { Id::LDM } else { Id::STM },
                if load { "ldm" } else { "stm" },
                small,
                mask,
                load,
                !load || mask & (1 << small) == 0,
            )?
        }
        26 | 27 => {
            let cond = ((h >> 8) & 15) as u8;
            if h == 0xdefe || h == 0xdef9 {
                let id = if h == 0xdefe { Id::TRAP } else { Id::__BRKDIV0 };
                let mut i = c.instruction(id, id.name().unwrap(), vec![]);
                i.flow = Flow::Stop;
                i
            } else if cond >= 14 {
                let mut i = c.instruction(
                    if cond == 14 { Id::UDF } else { Id::SVC },
                    if cond == 14 { "udf" } else { "svc" },
                    vec![imm(h & 255)],
                );
                i.flow = Flow::Stop;
                i
            } else {
                if c.cc.is_some() {
                    return Err(c.invalid());
                }
                c.cc = Some(cond);
                c.direct(
                    Id::B,
                    "b",
                    c.address.wrapping_add(4),
                    signed((h & 255) << 1, 9),
                    Mode::Thumb,
                )
            }
        }
        28 => c.direct(
            Id::B,
            "b",
            c.address.wrapping_add(4),
            signed((h & 2047) << 1, 12),
            Mode::Thumb,
        ),
        _ if simd::thumb16_allocated(c, h) => {
            return Err(c.unsupported("T16 system or miscellaneous"))
        }
        _ => return Err(c.invalid()),
    };
    Ok(i.resolve(false))
}
