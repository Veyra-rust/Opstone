use super::*;
fn imm12(a: u32, b: u32) -> u32 {
    ((a & 0x400) << 1) | ((b >> 4) & 0x700) | (b & 255)
}
fn expanded(v: u32, capstone5: bool) -> Option<u32> {
    let byte = v & 255;
    if v >> 10 != 0 {
        return Some((128 | (v & 127)).rotate_right(v >> 7));
    }
    if !capstone5 && byte == 0 && v >> 8 != 0 {
        return None;
    }
    Some(match v >> 8 {
        0 => byte,
        1 => byte << 16 | byte,
        2 => byte << 24 | byte << 8,
        _ => byte * 0x01010101,
    })
}
pub(super) fn decode(
    mut c: Ctx,
    a: u32,
    b: u32,
    vector_slot: Option<u8>,
) -> Result<Instruction, DecodeError> {
    let w = (a << 16) | b;
    // The pinned Thumb VFP decoder interprets a VPT slot as a scalar
    // condition when a scalar VFP instruction occurs within the block.
    let vfp_ctx = if vector_slot.is_some() && simd::thumb_scalar_vfp(c, w) {
        Ctx {
            cc: vector_slot,
            ..c
        }
    } else {
        c
    };
    if let Some(result) = simd_immediate::decode(c, w).or_else(|| vfp::status_transfer(vfp_ctx, w))
    {
        return result.map(|i| i.resolve(false));
    }
    if !c.capstone5 {
        if let Some(i) = mve::status_memory(vfp_ctx, w) {
            return Ok(i.resolve(false));
        }
        if c.mclass {
            if let Some(i) = simd::mve(c, (a << 16) | b) {
                return i.map(|i| i.resolve(false));
            }
        }
        if let Some(result) = mve::loops(c, (a << 16) | b) {
            return result.map(|i| i.resolve(false));
        }
    }
    if let Some(i) = mclass::system_register(c, w) {
        return i.map(|i| i.resolve(false));
    }
    if let Some(i) = system::decode(c, (a << 16) | b) {
        return Ok(i.resolve(false));
    }
    if a == 0xe89f {
        if let Some(i) = vector_lists::clear_gpr(c, w) {
            return i.map(|i| i.resolve(false));
        }
    }
    if let Some(i) = scalar_extensions::decode(c, w) {
        return i.map(|i| i.resolve(false));
    }
    if let Some(i) = security::decode(c, (a << 16) | b) {
        return Ok(i.resolve(false));
    }
    if !c.mclass && simd_memory::is_encoding(c, (a << 16) | b) {
        return simd_memory::decode(c, (a << 16) | b)
            .map(|i| i.resolve(false))
            .ok_or_else(|| c.invalid());
    }
    let rn = a & 15;
    let rd = (b >> 8) & 15;
    let rt = b >> 12;
    let rm = b & 15;
    let mut wide = false;
    if matches!(a >> 8, 0xef | 0xff | 0xf9) {
        if let Some(i) = simd::decode(c, (a << 16) | b) {
            return Ok(i.resolve(false));
        }
    }
    let i = if a & 0xf800 == 0xf000 && b & 0x8000 != 0 {
        let sign = (a >> 10) & 1;
        let j1 = (b >> 13) & 1;
        let j2 = (b >> 11) & 1;
        let pc = c.address.wrapping_add(4);
        match b & 0xd000 {
            0x8000 => {
                let cond = ((a >> 6) & 15) as u8;
                if cond >= 14 {
                    return Err(c.unsupported("T32 system/control"));
                }
                let disp =
                    (sign << 20) | (j2 << 19) | (j1 << 18) | ((a & 63) << 12) | ((b & 2047) << 1);
                c.cc = Some(cond);
                wide = true;
                c.direct(Id::B, "b", pc, signed(disp, 21), Mode::Thumb)
            }
            kind => {
                let exchange = kind == 0xc000;
                if exchange && (b & 1 != 0 || c.mclass) {
                    return Err(c.invalid());
                }
                let disp = (sign << 24)
                    | ((1 ^ j1 ^ sign) << 23)
                    | ((1 ^ j2 ^ sign) << 22)
                    | ((a & 1023) << 12)
                    | ((b & 2047) << 1);
                wide = kind == 0x9000;
                let (id, name) = if exchange {
                    (Id::BLX, "blx")
                } else if wide {
                    (Id::B, "b")
                } else {
                    (Id::BL, "bl")
                };
                c.direct(
                    id,
                    name,
                    if exchange { pc & !3 } else { pc },
                    signed(disp, 25),
                    if exchange { Mode::Arm } else { Mode::Thumb },
                )
            }
        }
    } else if a & 0xfbf0 == 0xf240 || a & 0xfbf0 == 0xf2c0 {
        let top = a & 128 != 0;
        let mut i = c.instruction(
            if top { Id::MOVT } else { Id::MOVW },
            if top { "movt" } else { "movw" },
            vec![
                reg(rd, if top { RW } else { WR }),
                imm((rn << 12) | imm12(a, b)),
            ],
        );
        i.writeback = top;
        i
    } else if a & 0xfbf0 == 0xf200 || a & 0xfbf0 == 0xf2a0 {
        let sub = a & 128 != 0;
        let v = imm12(a, b);
        if rn == 15 && (!sub || v != 0) {
            wide = true;
            c.instruction(
                Id::ADR,
                "adr",
                vec![reg(rd, WR), imm(if sub { -(v as i32) } else { v as i32 })],
            )
        } else {
            c.instruction(
                if sub { Id::SUBW } else { Id::ADDW },
                if sub { "subw" } else { "addw" },
                vec![reg(rd, WR), reg(rn, RD), imm(v)],
            )
        }
    } else if let Some(i) = media::thumb(c, a, b) {
        i?
    } else if ((a & 0xfa00 == 0xf000) || (a & 0xfe00 == 0xea00)) && b & 0x8000 == 0 {
        let immediate = a & 0xf000 == 0xf000;
        let code = (a >> 5) & 15;
        let s = a & 16 != 0;
        let mut rhs = if immediate {
            imm(expanded(imm12(a, b), c.capstone5).ok_or_else(|| c.invalid())?)
        } else {
            reg(rm, RD)
        };
        let shamt = ((b >> 10) & 0x1c) | ((b >> 6) & 3);
        if !immediate {
            rhs.shift = shifted(b >> 4, shamt);
        }
        let (id, name) = match code {
            0 => (Id::AND, "and"),
            1 => (Id::BIC, "bic"),
            2 => (Id::ORR, "orr"),
            3 => (Id::ORN, "orn"),
            4 => (Id::EOR, "eor"),
            8 => (Id::ADD, "add"),
            10 => (Id::ADC, "adc"),
            11 => (Id::SBC, "sbc"),
            13 => (Id::SUB, "sub"),
            14 => (Id::RSB, "rsb"),
            _ => return Err(c.unsupported("T32 data processing")),
        };
        let pc_flags = rd == 15 && s;
        let test = pc_flags && matches!(code, 0 | 4 | 8 | 13);
        let unary = rn == 15 && matches!(code, 2 | 3);
        let allocated_id = if unary {
            if code == 2 {
                Id::MOV
            } else {
                Id::MVN
            }
        } else {
            id
        };
        if pc_flags && !test && !softfail::thumb_selects(c, w, allocated_id) {
            return Err(c.invalid());
        }
        let mut i = if test {
            let (id, name) = match code {
                0 => (Id::TST, "tst"),
                4 => (Id::TEQ, "teq"),
                8 => (Id::CMN, "cmn"),
                13 => (Id::CMP, "cmp"),
                _ => return Err(c.invalid()),
            };
            wide = true;
            c.instruction(id, name, vec![reg(rn, RD), rhs])
        } else if unary {
            wide = !immediate || code == 2;
            if let Some(sh) = rhs.shift.filter(|_| code == 2) {
                rhs.shift = None;
                let (id, name) = match sh.kind {
                    ShiftKind::Lsl => (Id::LSL, "lsl"),
                    ShiftKind::Lsr => (Id::LSR, "lsr"),
                    ShiftKind::Asr => (Id::ASR, "asr"),
                    ShiftKind::Ror => (Id::ROR, "ror"),
                    ShiftKind::Rrx => (Id::RRX, "rrx"),
                    ShiftKind::Uxtw => return Err(c.invalid()),
                };
                let mut args = vec![reg(rd, WR), rhs];
                if let ShiftAmount::Immediate(n) = sh.amount {
                    if sh.kind != ShiftKind::Rrx {
                        args.push(imm(n));
                    } else {
                        wide = false;
                    }
                }
                let mut i = c.instruction(id, name, args);
                if id == Id::RRX {
                    i.read(R::CPSR);
                }
                i
            } else {
                c.instruction(
                    if code == 2 { Id::MOV } else { Id::MVN },
                    if code == 2 { "mov" } else { "mvn" },
                    vec![reg(rd, WR), rhs],
                )
            }
        } else {
            wide = if immediate {
                matches!(code, 8 | 13 | 14)
            } else {
                !matches!(code, 3 | 14)
            };
            c.instruction(id, name, vec![reg(rd, WR), reg(rn, RD), rhs])
        };
        if s {
            i.flags(!test);
        }
        if matches!(code, 10 | 11) {
            i.read(R::CPSR);
        }
        i
    } else if a & 0xfe00 == 0xf800 && (a >> 5) & 3 != 3 {
        let load = a & 16 != 0;
        let sig = a & 256 != 0;
        let bits = (a >> 5) & 3;
        let (mut id, mut name) = match (load, sig, bits) {
            (true, false, 2) => (Id::LDR, "ldr"),
            (false, false, 2) => (Id::STR, "str"),
            (true, false, 1) => (Id::LDRH, "ldrh"),
            (false, false, 1) => (Id::STRH, "strh"),
            (true, false, 0) => (Id::LDRB, "ldrb"),
            (false, false, 0) => (Id::STRB, "strb"),
            (true, true, 1) => (Id::LDRSH, "ldrsh"),
            (true, true, 0) => (Id::LDRSB, "ldrsb"),
            _ => return Err(c.unsupported("T32 load/store hint")),
        };
        let preload = load
            && rt == 15
            && bits != 2
            && (rn == 15 || a & 128 != 0 || b & 2048 == 0 || (b >> 8) & 15 == 12);
        if !load && rn == 15 {
            return Err(c.invalid());
        }
        if preload {
            (id, name) = match (bits, sig) {
                (0, false) => (Id::PLD, "pld"),
                (0, true) => (Id::PLI, "pli"),
                (1, false) => (Id::PLDW, "pldw"),
                _ => return Err(c.invalid()),
            };
        }
        let memacc = if preload {
            RD
        } else if !load {
            WR
        } else if rn == 15 || (a & 128 == 0 && b & 2048 != 0 && (b & 256 != 0 || b & 1536 == 1536))
        {
            RD
        } else {
            Access(0)
        };
        let mut wb = false;
        let addr = if a & 128 != 0 || rn == 15 {
            wide = true;
            let val = (b & 4095) as i32;
            memory(
                rn,
                None,
                if a & 128 != 0 { val } else { -val },
                false,
                memacc,
            )
        } else if b & 2048 != 0 {
            let pre = b & 1024 != 0;
            let up = b & 512 != 0;
            wb = b & 256 != 0;
            if !pre && !wb {
                return Err(c.invalid());
            }
            if pre && up && !wb {
                (id, name) = match id {
                    Id::LDR => (Id::LDRT, "ldrt"),
                    Id::LDRB => (Id::LDRBT, "ldrbt"),
                    Id::LDRH => (Id::LDRHT, "ldrht"),
                    Id::LDRSB => (Id::LDRSBT, "ldrsbt"),
                    Id::LDRSH => (Id::LDRSHT, "ldrsht"),
                    Id::STR => (Id::STRT, "strt"),
                    Id::STRB => (Id::STRBT, "strbt"),
                    _ => (Id::STRHT, "strht"),
                };
            }
            let v = (b & 255) as i32;
            let mut addr = memory(rn, None, if up { v } else { -v }, !pre, memacc);
            if let OperandValue::Memory(ref mut m) = addr.value {
                m.subtract = !pre && !up && v == 0;
            }
            addr
        } else {
            if b & 0xfc0 != 0 {
                return Err(c.invalid());
            }
            wide = true;
            let mut addr = memory(rn, Some(rm), 0, false, memacc);
            if let OperandValue::Memory(ref mut m) = addr.value {
                m.shift = shifted(0, (b >> 4) & 3);
            }
            addr
        };
        {
            if id == Id::LDR
                && rn == 13
                && matches!(addr.value,OperandValue::Memory(m) if m.post_index && m.displacement==4)
            {
                return block(c, id, "pop", rn, 1 << rt, true, true).map(|i| i.resolve(false));
            }
            let mut i = if preload {
                wide = false;
                c.instruction(id, name, vec![addr])
            } else {
                xfer(c, id, name, rt, addr, load, wb)
            };
            i.zero_displacement = (rn == 15 && a & 128 == 0)
                || (a & 128 == 0 && b & 0xe00 == 0xc00)
                || (wb && b & 1024 != 0);
            i
        }
    } else if a & 0xfff0 == 0xe8d0 && b & 0xffe0 == 0xf000 {
        let half = b & 16 != 0;
        let mut addr = memory(rn, Some(rm), 0, false, RD);
        if let OperandValue::Memory(ref mut m) = addr.value {
            m.shift = shifted(0, u32::from(half));
        }
        let mut i = c.instruction(
            if half { Id::TBH } else { Id::TBB },
            if half { "tbh" } else { "tbb" },
            vec![addr],
        );
        i.flow = c.jump();
        i.target_mode = Some(Mode::Thumb);
        i
    } else if a & 0xfe40 == 0xe840 && a & 0x120 != 0 {
        let pre = a & 0x100 != 0;
        let wb = a & 0x20 != 0;
        let up = a & 0x80 != 0;
        let load = a & 16 != 0;
        let (id, name) = if load {
            (Id::LDRD, "ldrd")
        } else {
            (Id::STRD, "strd")
        };
        let v = ((b & 255) * 4) as i32;
        let mut addr = memory(
            rn,
            None,
            if up { v } else { -v },
            !pre,
            if load { RD } else { WR },
        );
        if let OperandValue::Memory(ref mut m) = addr.value {
            m.subtract = !pre && !up && v == 0;
        }
        let mut i = xfer(c, id, name, rt, addr, load, wb);
        i.zero_displacement = !up || (pre && wb);
        i.operands.insert(1, reg(rd, if load { WR } else { RD }));
        i
    } else if matches!(a & 0xffc0, 0xe880 | 0xe900) {
        let load = a & 16 != 0;
        let wb = a & 32 != 0;
        let db = a & 0x100 != 0;
        if !vector_lists::thumb_multiple(c, w) {
            return Err(c.invalid());
        }
        let stack = rn == 13 && wb && ((!load && db) || (load && !db));
        let (id, name) = match (load, db) {
            (false, false) => (Id::STM, "stm"),
            (false, true) => (Id::STMDB, "stmdb"),
            (true, false) => (Id::LDM, "ldm"),
            _ => (Id::LDMDB, "ldmdb"),
        };
        wide = stack || !db;
        block(
            c,
            id,
            if stack {
                if load {
                    "pop"
                } else {
                    "push"
                }
            } else {
                name
            },
            rn,
            b as u16,
            load,
            wb,
        )?
    } else if a & 0xfff0 == 0xfb00 && b & 0xe0 == 0 {
        let ra = b >> 12;
        let sub = b & 16 != 0;
        if ra == 15 && sub {
            return Err(c.invalid());
        }
        let (id, name) = if sub {
            (Id::MLS, "mls")
        } else if ra == 15 {
            (Id::MUL, "mul")
        } else {
            (Id::MLA, "mla")
        };
        let mut ops = vec![reg(rd, WR), reg(rn, RD), reg(rm, RD)];
        if ra != 15 {
            ops.push(reg(ra, RD));
        }
        c.instruction(id, name, ops)
    } else if let Some(i) = vfp::decode(vfp_ctx, w)
        .or_else(|| simd::decode(c, (a << 16) | b))
        .or_else(|| coprocessor::decode(c, (a << 16) | b))
    {
        i
    } else {
        if vector_lists::reserved(c, w)
            || w & 0xffe0_0000 == 0xe8c0_0000 && !simd::thumb_allocated(c, w)
        {
            return Err(c.invalid());
        }
        return Err(c.unsupported("T32 extension/data processing"));
    };
    Ok(i.resolve(wide))
}
