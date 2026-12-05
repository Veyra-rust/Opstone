//! Intel assembly rendering from an already-decoded public instruction.
use super::{
    mask,
    tables::{self, printer as p},
    Instruction, InstructionId as Id, Memory, Mode, OperandValue, Register as R,
};
use std::fmt;

pub(super) fn num(f: &mut impl fmt::Write, n: u64) -> fmt::Result {
    if n > 9 {
        write!(f, "{n:#x}")
    } else {
        write!(f, "{n}")
    }
}
fn reg(f: &mut impl fmt::Write, r: R, mode: Mode) -> fmt::Result {
    f.write_str(r.name_in(mode).unwrap_or("?"))
}
pub(super) fn memory_prefix(ins: &Instruction, width: u16, printer: u8) -> &'static str {
    match printer {
        p::anymem => "",
        p::opaquemem
            if matches!(
                ins.id,
                Id::SGDT
                    | Id::SIDT
                    | Id::LGDT
                    | Id::LIDT
                    | Id::FXRSTOR
                    | Id::FXSAVE
                    | Id::LJMP
                    | Id::LCALL
            ) =>
        {
            ""
        }
        p::opaquemem => "ptr ",
        p::f80mem if matches!(ins.id, Id::FBLD | Id::FBSTP) => "",
        _ => match width {
            8 => "byte ptr ",
            16 => "word ptr ",
            32 => "dword ptr ",
            64 => "qword ptr ",
            80 => "xword ptr ",
            128 => "xmmword ptr ",
            256 => "ymmword ptr ",
            512 => "zmmword ptr ",
            _ => "",
        },
    }
}
fn mem(
    f: &mut impl fmt::Write,
    ins: &Instruction,
    m: Memory,
    width: u16,
    printer: u8,
) -> fmt::Result {
    f.write_str(memory_prefix(ins, width, printer))?;
    if let Some(r) = m.segment {
        reg(f, r, ins.mode)?;
        f.write_str(":")?
    }
    f.write_str("[")?;
    if let Some(r) = m.base {
        reg(f, r, ins.mode)?
    }
    let index = m.index.filter(|&r| r != R::EIZ);
    if let Some(r) = index {
        if m.base.is_some() {
            f.write_str(" + ")?
        }
        reg(f, r, ins.mode)?;
        if m.scale != 1 {
            write!(f, "*{}", m.scale)?
        }
    }
    if m.base.is_none() && index.is_none() {
        num(
            f,
            if m.displacement < 0 {
                mask(m.displacement, ins.mode.bits())
            } else {
                m.displacement
            } as u64,
        )?
    } else if m.displacement != 0 {
        f.write_str(if m.displacement < 0 { " - " } else { " + " })?;
        num(f, m.displacement.unsigned_abs())?
    }
    f.write_str("]")
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        if self.layout.0[4] != 0 {
            f.write_str(" ")?
        }
        self.write_operands(f)
    }
}
impl Instruction {
    /// Append the Intel operand text to a caller-provided output buffer.
    pub fn write_operands(&self, f: &mut impl fmt::Write) -> fmt::Result {
        let mut operands = self.operands.iter();
        for (p, n) in self.layout.ops() {
            if p == p::TextXmm {
                f.write_str("xmm0")?;
                continue;
            }
            if matches!(p, p::ImplicitSt0 | p::ImplicitOne) {
                operands.next();
                continue;
            }
            if p == p::Lit {
                f.write_str(tables::string(usize::from(n)))?;
                continue;
            }
            if matches!(p, p::Broadcast | p::ZeroMask | p::Sae) {
                continue;
            }
            if p == p::RoundingControl {
                f.write_str(self.rounding.ok_or(fmt::Error)?.decorator())?;
                continue;
            }
            let Some(op) = operands.next() else {
                return Err(fmt::Error);
            };
            match op.value {
                OperandValue::Register(r) => reg(f, r, self.mode)?,
                OperandValue::Memory(m) => mem(f, self, m, op.width, p)?,
                OperandValue::Immediate(v) => {
                    let unsigned = p == p::PCRelImm
                        || matches!(
                            self.id,
                            Id::MOV
                                | Id::MOVABS
                                | Id::AND
                                | Id::OR
                                | Id::XOR
                                | Id::LJMP
                                | Id::LCALL
                        );
                    if unsigned {
                        num(
                            f,
                            if p == p::PCRelImm {
                                v as u64
                            } else {
                                mask(v, op.width) as u64
                            },
                        )?
                    } else {
                        if v < 0 {
                            f.write_str("-")?
                        }
                        num(f, v.unsigned_abs())?
                    }
                }
            }
        }
        Ok(())
    }
}
