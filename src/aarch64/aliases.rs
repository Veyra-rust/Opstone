//! Architectural aliases prioritized before the generated alias patterns.
//! Rules follow AArch64InstPrinter.c and AArch64AddressingModes.h.
use super::decode::{Raw, RawOperand};
use super::metadata::sys_alias;
use super::writer::{logical, ImmStyle, Layout, Piece};
use super::Register;

fn reg(raw: &Raw, index: usize) -> Option<Register> {
    match *raw.operands.get(index)? {
        RawOperand::Reg(id) => Some(Register(id)),
        _ => None,
    }
}

fn imm(raw: &Raw, index: usize) -> Option<i64> {
    match *raw.operands.get(index)? {
        RawOperand::Imm(value) => Some(value),
        _ => None,
    }
}

fn register(index: usize, reg: Register) -> Option<Piece> {
    Some(Piece::Reg {
        index,
        id: reg.0,
        spelling: reg.name()?,
    })
}

fn wreg(reg: Register) -> Register {
    match reg {
        Register::XZR => Register::WZR,
        Register::SP => Register::WSP,
        Register::FP => Register::W29,
        Register::LR => Register::W30,
        Register(n) if (Register::X0.0..=Register::X28.0).contains(&n) => {
            Register(Register::W0.0 + n - Register::X0.0)
        }
        _ => reg,
    }
}

fn immediate(index: usize, value: i64, style: ImmStyle) -> Piece {
    Piece::Imm {
        index,
        value,
        style,
    }
}

fn append(pieces: &mut Vec<Piece>, op: Piece) {
    if !pieces.is_empty() {
        pieces.push(Piece::Literal(", "));
    }
    pieces.push(op);
}

fn bitfield(raw: &Raw, opcode: &str) -> Option<Layout> {
    let inserting = opcode.starts_with("BFM");
    let signed = opcode.starts_with("SBFM");
    let width = if opcode.contains('X') { 64 } else { 32 };
    // BFM has a tied destination in slot 1.
    let src_index = if inserting { 2 } else { 1 };
    let src = reg(raw, src_index)?;
    let ri = src_index + 1;
    let si = src_index + 2;
    let r = imm(raw, ri)?;
    let s = imm(raw, si)?;
    let mut pieces = vec![register(0, reg(raw, 0)?)?];
    let mnemonic;
    if inserting {
        let clear = matches!(src, Register::XZR | Register::WZR) && (r == 0 || s < r);
        mnemonic = if clear {
            "bfc"
        } else if s < r {
            "bfi"
        } else {
            "bfxil"
        };
        if !clear {
            append(&mut pieces, register(src_index, src)?);
        }
        let (lsb, count) = if clear || s < r {
            ((width - r) % width, s + 1)
        } else {
            (r, s - r + 1)
        };
        append(&mut pieces, immediate(ri, lsb, ImmStyle::Decimal));
        append(&mut pieces, immediate(si, count, ImmStyle::Decimal));
    } else {
        let extend = match (signed, width, r, s) {
            (true, _, 0, 7) => Some("sxtb"),
            (true, _, 0, 15) => Some("sxth"),
            (true, 64, 0, 31) => Some("sxtw"),
            (false, 32, 0, 7) => Some("uxtb"),
            (false, 32, 0, 15) => Some("uxth"),
            _ => None,
        };
        if let Some(name) = extend {
            mnemonic = name;
            append(&mut pieces, register(src_index, wreg(src))?);
        } else {
            append(&mut pieces, register(src_index, src)?);
            if s == width - 1 {
                mnemonic = if signed { "asr" } else { "lsr" };
                append(&mut pieces, immediate(ri, r, ImmStyle::Decimal));
            } else if !signed && s + 1 == r {
                mnemonic = "lsl";
                append(&mut pieces, immediate(ri, width - 1 - s, ImmStyle::Decimal));
            } else {
                let (lsb, count);
                if r > s {
                    mnemonic = if signed { "sbfiz" } else { "ubfiz" };
                    (lsb, count) = (width - r, s + 1);
                } else {
                    mnemonic = if signed { "sbfx" } else { "ubfx" };
                    (lsb, count) = (r, s - r + 1);
                }
                append(&mut pieces, immediate(ri, lsb, ImmStyle::Signed));
                append(&mut pieces, immediate(si, count, ImmStyle::Signed));
            }
        }
    }
    Some(Layout {
        mnemonic,
        alias: true,
        pieces,
    })
}

fn fits_movz(value: u64, width: u8) -> bool {
    (0..width)
        .step_by(16)
        .any(|shift| value & !(0xffff_u64 << shift) == 0)
}

fn mov(raw: &Raw, opcode: &str, explicit_wide: bool) -> Option<Layout> {
    let width = if opcode.contains('X') { 64 } else { 32 };
    let mask = u64::MAX >> (64 - width);
    let (source, value) = if opcode.starts_with("ORR") {
        if !matches!(reg(raw, 1)?, Register::XZR | Register::WZR) {
            return None;
        }
        let bits = logical(imm(raw, 2)?, width)?;
        if fits_movz(bits, width) || fits_movz(!bits & mask, width) {
            return None;
        }
        (2, bits)
    } else {
        let val = imm(raw, 1)? as u64;
        let shift = imm(raw, 2)?;
        if shift != 0 && (explicit_wide || val == 0) {
            return None;
        }
        let bits = val << shift;
        if opcode.starts_with("MOVN") {
            let negated = !bits & mask;
            if fits_movz(negated, width) {
                return None;
            }
            (1, negated)
        } else {
            (1, bits)
        }
    };
    let value = if width == 32 {
        i64::from(value as i32)
    } else {
        value as i64
    };
    Some(Layout {
        mnemonic: "mov",
        alias: true,
        pieces: vec![
            register(0, reg(raw, 0)?)?,
            Piece::Literal(", "),
            immediate(source, value, ImmStyle::Signed),
        ],
    })
}

fn system(raw: &Raw, paired: bool) -> Option<Layout> {
    let op1 = imm(raw, 0)?;
    let cn = imm(raw, 1)?;
    let cm = imm(raw, 2)?;
    let op2 = imm(raw, 3)?;
    let enc = ((op1 << 11) | (cn << 7) | (cm << 3) | op2) as u16;
    let nxs = paired && cn == 9;
    let (mnemonic, name, value, needs_reg) = if paired {
        if !matches!(cn, 8 | 9) {
            return None;
        }
        let (m, n, v, _) = sys_alias(if nxs { enc & !(1 << 7) } else { enc })?;
        if m != "tlbi" {
            return None;
        }
        ("tlbip", n, v, true)
    } else if cn == 7 && cm == 3 && op1 == 3 {
        let m = match op2 {
            4 => "cfp",
            5 => "dvp",
            6 => "cosp",
            7 => "cpp",
            _ => return None,
        };
        (m, "rctx", 0, true)
    } else {
        let (m, n, v, r) = sys_alias(enc)?;
        let valid = match (cn, cm) {
            (7, 1) => op1 == 0 && m == "ic",
            (7, 5) => m == "ic",
            (7, 4 | 6 | 10..=14) => m == "dc",
            (7, 8 | 9) => m == "at",
            (8 | 9, _) => m == "tlbi",
            _ => false,
        };
        if !valid {
            return None;
        }
        (m, n, v, r)
    };
    let mut pieces = vec![Piece::Named {
        index: 0,
        value,
        name,
    }];
    if name == "rctx" {
        pieces[0] = Piece::Literal("rctx");
    }
    if nxs {
        pieces.push(Piece::Literal("nxs"));
    }
    if needs_reg {
        let pair = reg(raw, 4)?;
        if paired {
            let (r0, r1) = match pair {
                Register::XZR => (pair, pair),
                Register::LR_XZR => (Register::LR, Register::XZR),
                Register::X28_FP => (Register::X28, Register::FP),
                Register(id) if (Register::X0_X1.0..=Register::X26_X27.0).contains(&id) => {
                    let even = Register::X0.0 + (id - Register::X0_X1.0) * 2;
                    (Register(even), Register(even + 1))
                }
                _ => return None,
            };
            append(&mut pieces, register(4, r0)?);
            append(&mut pieces, register(4, r1)?);
        } else {
            append(&mut pieces, register(4, pair)?);
        }
    }
    Some(Layout {
        mnemonic,
        alias: true,
        pieces,
    })
}

pub(super) fn special(raw: &Raw, opcode: &str, explicit_wide: bool) -> Option<Layout> {
    match opcode {
        "SBFMXri" | "SBFMWri" | "UBFMXri" | "UBFMWri" | "BFMXri" | "BFMWri" => {
            bitfield(raw, opcode)
        }
        "MOVZXi" | "MOVZWi" | "MOVNXi" | "MOVNWi" | "ORRXri" | "ORRWri" => {
            mov(raw, opcode, explicit_wide)
        }
        "SYSxt" => system(raw, false),
        "SYSPxt" | "SYSPxt_XZR" => system(raw, true),
        // The raw decoder selects RPRFM in the fallback table, before formatting.
        _ => None,
    }
}

pub(super) fn register_names(layout: &mut Layout) {
    for piece in &mut layout.pieces {
        if let Piece::Reg { spelling, .. } = piece {
            match *spelling {
                "x29" => *spelling = "fp",
                "x30" => *spelling = "lr",
                _ => {}
            }
        }
    }
}
