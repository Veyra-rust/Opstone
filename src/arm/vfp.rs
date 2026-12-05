//! Scalar floating-point instructions shared by A32 and T32. The extra
//! register bit is low for S registers and high for D registers.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Precision {
    Half,
    Single,
    Double,
}

impl Precision {
    fn suffix(self) -> &'static str {
        match self {
            Self::Half => "f16",
            Self::Single => "f32",
            Self::Double => "f64",
        }
    }
    fn register(self, field: u32, extension: u32) -> R {
        if self == Self::Double {
            R(R::D0.0 + (field | extension << 4) as u16)
        } else {
            R(R::S0.0 + (field << 1 | extension) as u16)
        }
    }
}

fn operand(r: R, access: Access) -> Operand {
    Operand {
        value: OperandValue::Register(r),
        access,
        shift: None,
    }
}

pub(super) fn write_float(out: &mut impl fmt::Write, value: f64) -> fmt::Result {
    let scientific = format!("{value:.6e}");
    let (mantissa, exponent) = scientific.split_once('e').ok_or(fmt::Error)?;
    let exponent: i32 = exponent.parse().map_err(|_| fmt::Error)?;
    write!(out, "#{mantissa}e{exponent:+03}")
}

fn scalar(c: Ctx, id: Id, suffix: &str, operands: Vec<Operand>) -> Instruction {
    let name = format!("{}.{suffix}", id.name().expect("named VFP instruction"));
    c.instruction(id, &name, operands)
}

pub(super) fn fp_immediate(byte: u8) -> f64 {
    let encoded = u32::from(byte);
    let sign = u64::from(encoded >> 7);
    let exp = ((encoded >> 4) & 7) ^ 4;
    let biased = 1020 + exp;
    f64::from_bits(sign << 63 | u64::from(biased) << 52 | u64::from(encoded & 15) << 48)
}

fn arithmetic(c: Ctx, w: u32, precision: Precision) -> Option<Instruction> {
    let d = precision.register((w >> 12) & 15, (w >> 22) & 1);
    let n = precision.register((w >> 16) & 15, (w >> 7) & 1);
    let m = precision.register(w & 15, (w >> 5) & 1);
    let group = (w >> 20) & 0xb;
    let variant = (w >> 6) & 1;
    if group == 11 {
        return unary(c, w, precision, d, m);
    }
    let (id, accumulate) = match (group, variant) {
        (0, 0) => (Id::VMLA, true),
        (0, 1) => (Id::VMLS, true),
        (1, 0) => (Id::VNMLS, true),
        (1, 1) => (Id::VNMLA, true),
        (2, 0) => (Id::VMUL, false),
        (2, 1) => (Id::VNMUL, false),
        (3, 0) => (Id::VADD, false),
        (3, 1) => (Id::VSUB, false),
        (8, 0) => (Id::VDIV, false),
        (9, 0) => (Id::VFNMS, true),
        (9, 1) => (Id::VFNMA, true),
        (10, 0) => (Id::VFMA, true),
        (10, 1) => (Id::VFMS, true),
        _ => return None,
    };
    let mut i = scalar(
        c,
        id,
        precision.suffix(),
        vec![
            operand(d, if accumulate { RW } else { WR }),
            operand(n, RD),
            operand(m, RD),
        ],
    );
    i.writeback = accumulate;
    Some(i)
}

fn unary(c: Ctx, w: u32, p: Precision, d: R, m: R) -> Option<Instruction> {
    let sub = (w >> 16) & 15;
    let high = w & 0x80 != 0;
    if w & 0x40 == 0 {
        if w & 0xe0 != 0 {
            return None;
        }
        return Some(scalar(
            c,
            Id::VMOV,
            p.suffix(),
            vec![
                operand(d, WR),
                Operand {
                    value: OperandValue::FloatingPoint(fp_immediate(
                        (((w >> 12) & 0xf0) | (w & 15)) as u8,
                    )),
                    access: Access(0),
                    shift: None,
                },
            ],
        ));
    }
    if matches!(sub, 4 | 5) {
        if sub == 5 && w & 0x2f != 0 {
            return None;
        }
        let rhs = if sub == 4 { operand(m, RD) } else { imm(0) };
        let mut i = scalar(
            c,
            if high { Id::VCMPE } else { Id::VCMP },
            p.suffix(),
            vec![operand(d, RD), rhs],
        );
        i.write(R::FPSCR_NZCV);
        i.updates_flags = true;
        return Some(i);
    }
    let id = match (sub, high) {
        (0, false) if p != Precision::Half => Id::VMOV,
        (0, true) => Id::VABS,
        (1, false) => Id::VNEG,
        (1, true) => Id::VSQRT,
        (6, false) => Id::VRINTR,
        (6, true) => Id::VRINTZ,
        (7, false) => Id::VRINTX,
        _ => return conversion(c, w, p, d),
    };
    Some(scalar(
        c,
        id,
        p.suffix(),
        vec![operand(d, WR), operand(m, RD)],
    ))
}

fn conversion(c: Ctx, w: u32, p: Precision, d: R) -> Option<Instruction> {
    use Precision::{Double, Half, Single};
    let sub = (w >> 16) & 15;
    let high = w & 0x80 != 0;
    let suffix = p.suffix();
    let (dst_type, src_type, dst_regs, src_regs, id) = match sub {
        2 | 3 if p != Half => {
            let id = if high { Id::VCVTT } else { Id::VCVTB };
            if sub == 2 {
                (suffix, "f16", p, Single, id)
            } else {
                ("f16", suffix, Single, p, id)
            }
        }
        3 if p == Half => (
            "bf16",
            "f32",
            Single,
            Single,
            if high { Id::VCVTT } else { Id::VCVTB },
        ),
        7 if high && p != Half => {
            let other = if p == Double { Single } else { Double };
            (other.suffix(), suffix, other, p, Id::VCVT)
        }
        8 => (
            suffix,
            if high { "s32" } else { "u32" },
            p,
            Single,
            Id::VCVT,
        ),
        12 | 13 => (
            if sub == 13 { "s32" } else { "u32" },
            suffix,
            Single,
            p,
            if high { Id::VCVT } else { Id::VCVTR },
        ),
        10 | 11 | 14 | 15 => {
            let width = if high { 32 } else { 16 };
            let bits = ((w & 15) << 1) | ((w >> 5) & 1);

            let fixed = match (sub & 1, high) {
                (0, false) => "s16",
                (0, true) => "s32",
                (1, false) => "u16",
                _ => "u32",
            };
            let types = if sub < 12 {
                format!("{suffix}.{fixed}")
            } else {
                format!("{fixed}.{suffix}")
            };
            let mut i = scalar(
                c,
                Id::VCVT,
                &types,
                vec![
                    operand(d, RW),
                    operand(d, RW),
                    imm(i64::from(width) - i64::from(bits)),
                ],
            );
            i.writeback = true;
            i.decimal_immediates = width == 16;
            return Some(i);
        }
        _ => return None,
    };
    let dest = dst_regs.register((w >> 12) & 15, (w >> 22) & 1);
    let source = src_regs.register(w & 15, (w >> 5) & 1);
    let partial = sub == 3;
    let mut i = scalar(
        c,
        id,
        &format!("{dst_type}.{src_type}"),
        vec![
            operand(dest, if partial { RW } else { WR }),
            operand(source, RD),
        ],
    );
    i.writeback = partial;
    if id == Id::VCVTR {
        i.read(R::FPSCR);
    }
    Some(i)
}

pub(super) fn status_transfer(c: Ctx, word: u32) -> Option<Result<Instruction, DecodeError>> {
    if word >> 28 == 15
        || word & 0x0fe0_0f10 != 0x0ee0_0a10
        || (word & 0xef != 0 && !simd::same_vfp_leaf(c, word, word & !0xef))
    {
        return None;
    }
    let read = word & (1 << 20) != 0;
    let rt = (word >> 12) & 15;
    let selector = (word >> 16) & 15;
    let status = match selector {
        0 => R::FPSID,
        1 => R::FPSCR,
        2 if c.v8 => R::FPSCR_NZCVQC,
        5 if read => R::MVFR2,
        6 if read => R::MVFR1,
        7 if read => R::MVFR0,
        8 => R::FPEXC,
        9 => R::FPINST,
        10 => R::FPINST2,
        12 if c.v8 && c.mclass => R::VPR,
        13 if c.v8 && c.mclass => R::P0,
        14 if c.v8 => R::FPCXTNS,
        15 if c.v8 => R::FPCXTS,
        _ => return Some(Err(c.invalid())),
    };
    if read {
        let flags = status == R::FPSCR && rt == 15;
        let destination = if flags { R::APSR_NZCV } else { gpr(rt) };
        let mut i = c.instruction(
            Id::VMRS,
            "vmrs",
            vec![operand(destination, WR), operand(status, RD)],
        );
        if selector < 12 {
            i.read(if flags { R::FPSCR_NZCV } else { R::FPSCR });
        }
        if flags {
            i.flags(false);
        }
        return Some(Ok(i));
    }
    // The extended VMSR opcodes have a literal sysreg in the printer and a
    // single GPR in Capstone's operand detail. Preserve both representations.
    let extended = selector == 2 || selector >= 12;
    let mut operands = Vec::with_capacity(2);
    if !extended {
        operands.push(operand(status, WR));
    }
    operands.push(reg(rt, RD));
    let mut i = c.instruction(Id::VMSR, "vmsr", operands);
    if extended {
        i.implicit_status_destination = Some(status);
        if status == R::VPR {
            i.write(R::VPR);
        }
    } else {
        i.write(R::FPSCR);
        i.updates_flags = true;
    }
    Some(Ok(i))
}

pub(super) fn decode(c: Ctx, w: u32) -> Option<Instruction> {
    let p = match (w >> 8) & 15 {
        9 => Precision::Half,
        10 => Precision::Single,
        11 => Precision::Double,
        _ => return None,
    };
    if w >> 28 == 15 {
        return None;
    }
    if let Some(i) = vector_lists::vfp(c, w) {
        return Some(i);
    }
    let d = p.register((w >> 12) & 15, (w >> 22) & 1);
    let load = w & (1 << 20) != 0;
    if w & 0x0f20_0000 == 0x0d00_0000 {
        let positive = w & (1 << 23) != 0;
        let offset = (w & 255) as i32 * if p == Precision::Half { 2 } else { 4 };
        let mut addr = memory(
            (w >> 16) & 15,
            None,
            if positive { offset } else { -offset },
            false,
            if load { RD } else { WR },
        );
        if let OperandValue::Memory(ref mut mem) = addr.value {
            mem.subtract = !positive;
        }
        let (id, name) = match (load, p) {
            (true, Precision::Half) => (Id::VLDR, "vldr.16"),
            (false, Precision::Half) => (Id::VSTR, "vstr.16"),
            (true, _) => (Id::VLDR, "vldr"),
            (false, _) => (Id::VSTR, "vstr"),
        };
        return Some(c.instruction(id, name, vec![operand(d, if load { WR } else { RD }), addr]));
    }
    if w & 0x0fe0_00d0 == 0x0c40_0010 && p != Precision::Half {
        let rt = (w >> 12) & 15;
        let rt2 = (w >> 16) & 15;
        let fp = p.register(w & 15, (w >> 5) & 1);
        let access = if load { RD } else { WR };
        let mut v = vec![operand(fp, access)];
        if p == Precision::Single {
            if fp == R::S31 {
                return None;
            }
            v.push(operand(R(fp.0 + 1), access));
        }
        let acc = if load { WR } else { RD };
        let cpu = [reg(rt, acc), reg(rt2, acc)];
        let operands = if load {
            cpu.into_iter().chain(v).collect()
        } else {
            v.extend(cpu);
            v
        };
        return Some(c.instruction(Id::VMOV, "vmov", operands));
    }
    if w & 0x0fe0_007f == 0x0e00_0010 && p != Precision::Double {
        let fp = p.register((w >> 16) & 15, (w >> 7) & 1);
        let rt = (w >> 12) & 15;
        let operands = if load {
            vec![reg(rt, WR), operand(fp, RD)]
        } else {
            vec![operand(fp, WR), reg(rt, RD)]
        };
        return Some(c.instruction(
            Id::VMOV,
            if p == Precision::Half {
                "vmov.f16"
            } else {
                "vmov"
            },
            operands,
        ));
    }
    if w & 0x0f00_0010 == 0x0e00_0000 {
        arithmetic(c, w, p)
    } else {
        None
    }
}
