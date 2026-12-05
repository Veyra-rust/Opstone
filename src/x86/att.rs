//! Assembly views of a decoded x86 instruction. Operand order and literal
//! decorations come from separate generated Intel and AT&T layouts.
use super::{
    format::num,
    mask,
    tables::{self, printer as p},
    Instruction, InstructionId as Id, Memory, Mode, Operand, OperandValue, Register,
};
use std::{borrow::Cow, fmt};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Syntax {
    #[default]
    Intel,
    Att,
}

/// Numeric rendering selected by the instruction's assembly template.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImmediateStyle {
    Operand,
    UnsignedByte,
    Address,
}

/// A selected assembly token, with template constants distinguished from
/// register fields and immediates encoded in the instruction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssemblyPart {
    Literal(&'static str),
    Register {
        name: &'static str,
        fixed: bool,
    },
    Immediate {
        value: i64,
        width: u16,
        style: ImmediateStyle,
    },
    Memory {
        value: Memory,
        prefix: &'static str,
        absolute_offset: bool,
        fixed_es: bool,
    },
}

/// Borrowed assembly view. The underlying instruction keeps Intel operand order.
pub struct FormattedInstruction<'a> {
    instruction: &'a Instruction,
    syntax: Syntax,
}

impl Instruction {
    pub fn display_with(&self, syntax: Syntax) -> FormattedInstruction<'_> {
        FormattedInstruction {
            instruction: self,
            syntax,
        }
    }
}

impl<'a> FormattedInstruction<'a> {
    pub fn mnemonic(&self) -> Cow<'a, str> {
        let i = self.instruction;
        if self.syntax == Syntax::Intel {
            return Cow::Borrowed(i.mnemonic());
        }
        let base = i.att.mnemonic();
        if base.contains('@') {
            // The decoder already expanded the shared comparison predicate.
            return Cow::Borrowed(i.mnemonic());
        }
        if base == "calll" && i.mode == Mode::X64 && i.target.is_some() {
            return Cow::Borrowed("callq");
        }
        if let Some((prefixes, _)) = i.mnemonic().rsplit_once(' ') {
            return Cow::Owned(format!("{prefixes} {base}"));
        }
        Cow::Borrowed(base)
    }

    /// Return the operands in the selected writer's public detail order.
    pub fn operands(&self) -> Vec<Operand> {
        let i = self.instruction;
        if self.syntax == Syntax::Intel {
            return i.operands.clone();
        }
        let mut inferred_immediate_width = false;
        let mut ops: Vec<Operand> = Vec::with_capacity(i.operands.len());
        for (kind, n) in i.att.ops() {
            match kind {
                p::Lit | p::RoundingControl | p::TextXmm | p::Sae => (),
                p::Broadcast | p::ZeroMask => {
                    if let Some(last) = ops.last_mut() {
                        if kind == p::ZeroMask {
                            last.zero_masking = true
                        } else {
                            last.broadcast = Some(n as u8)
                        }
                    }
                }
                _ => {
                    if kind == p::Reg
                        && matches!(
                            i.id,
                            Id::STOSB | Id::STOSW | Id::STOSD | Id::STOSQ | Id::FSTPNCE
                        )
                    {
                        continue;
                    }
                    let Some(mut op) = i.operands.get(usize::from(n & 255)).copied() else {
                        continue;
                    };
                    op.access = crate::Access((n >> 8) as u8);
                    if let OperandValue::Memory(ref mut mem) = op.value {
                        if mem.index.is_none() {
                            mem.scale = 1;
                        }
                    }
                    if kind == p::ImplicitOne {
                        op.width = i.operands[0].width;
                    }
                    inferred_immediate_width |=
                        kind == p::Operand && matches!(op.value, OperandValue::Immediate(_));
                    op.zero_masking = false;
                    op.broadcast = None;
                    ops.push(op);
                }
            }
        }
        // printOperand infers an immediate's width from the destination.
        // The U8Imm writer specifies an eight-bit width directly.
        if inferred_immediate_width
            && ops.len() > 1
            && !matches!(i.id, Id::LCALL | Id::LJMP | Id::JMP)
        {
            let width = ops[ops.len() - 1].width;
            for op in &mut ops {
                if matches!(op.value, OperandValue::Immediate(_)) {
                    op.width = width;
                }
            }
        }
        if i.id == Id::INVLPGA {
            ops.reverse();
        }
        ops
    }

    /// Register-access sets in the chosen syntax's public detail convention.
    pub fn registers_access(&self) -> (Vec<Register>, Vec<Register>) {
        let i = self.instruction;
        if self.syntax == Syntax::Intel {
            return (i.registers_read.clone(), i.registers_written.clone());
        }
        let mut read: Vec<_> = i
            .registers_read
            .iter()
            .copied()
            .take(usize::from(i.implicit_read))
            .collect();
        let mut written: Vec<_> = i
            .registers_written
            .iter()
            .copied()
            .take(usize::from(i.implicit_written))
            .collect();
        super::add_operand_access(&self.operands(), &mut read, &mut written);
        (read, written)
    }

    pub fn suppress_all_exceptions(&self) -> bool {
        let i = self.instruction;
        match self.syntax {
            Syntax::Intel => i.suppress_all_exceptions,
            Syntax::Att => i
                .att
                .ops()
                .any(|(p, _)| matches!(p, p::RoundingControl | p::Sae)),
        }
    }

    /// Visit operands and literal spans in this syntax's printing order.
    pub fn visit_assembly(&self, mut visit: impl FnMut(AssemblyPart)) {
        let i = self.instruction;
        let att = self.syntax == Syntax::Att;
        let mut ordered = i.operands.iter();
        for (kind, n) in (if att { i.att } else { i.layout }).ops() {
            let part = match kind {
                p::Lit => AssemblyPart::Literal(tables::string(usize::from(n))),
                p::TextXmm => AssemblyPart::Register {
                    name: "xmm0",
                    fixed: true,
                },
                p::RoundingControl => {
                    AssemblyPart::Literal(i.rounding.expect("rounding template").decorator())
                }
                p::Broadcast | p::ZeroMask | p::Sae => continue,
                _ => {
                    let op = if att {
                        i.operands.get(usize::from(n & 255))
                    } else {
                        ordered.next()
                    };
                    let Some(op) = op else {
                        continue;
                    };
                    if matches!(kind, p::ImplicitSt0 | p::ImplicitOne) {
                        continue;
                    }
                    match op.value {
                        OperandValue::Register(r) => AssemblyPart::Register {
                            name: r.name_in(i.mode).unwrap_or("?"),
                            fixed: kind == p::Reg,
                        },
                        OperandValue::Immediate(_) if kind == p::One => {
                            AssemblyPart::Literal(if att { "$1" } else { "1" })
                        }
                        OperandValue::Immediate(value) => AssemblyPart::Immediate {
                            value,
                            width: op.width,
                            style: match kind {
                                p::U8Imm => ImmediateStyle::UnsignedByte,
                                p::PCRelImm => ImmediateStyle::Address,
                                _ => ImmediateStyle::Operand,
                            },
                        },
                        OperandValue::Memory(value) => AssemblyPart::Memory {
                            value,
                            prefix: if att {
                                ""
                            } else {
                                super::format::memory_prefix(i, op.width, kind)
                            },
                            absolute_offset: matches!(
                                kind,
                                p::MemOffs8 | p::MemOffs16 | p::MemOffs32 | p::MemOffs64
                            ),
                            fixed_es: matches!(
                                kind,
                                p::DstIdx8 | p::DstIdx16 | p::DstIdx32 | p::DstIdx64
                            ),
                        },
                    }
                }
            };
            visit(part);
        }
    }

    pub fn write_operands(&self, f: &mut impl fmt::Write) -> fmt::Result {
        let i = self.instruction;
        if self.syntax == Syntax::Intel {
            return i.write_operands(f);
        }
        for (kind, n) in i.att.ops() {
            match kind {
                p::ImplicitSt0 | p::ImplicitOne | p::Broadcast | p::ZeroMask | p::Sae => (),
                p::Lit => f.write_str(tables::string(usize::from(n)))?,
                p::TextXmm => f.write_str("%xmm0")?,
                p::RoundingControl => f.write_str(i.rounding.ok_or(fmt::Error)?.decorator())?,
                _ => {
                    let op = i.operands.get(usize::from(n & 255)).ok_or(fmt::Error)?;
                    match op.value {
                        OperandValue::Register(r) => register(f, r, i.mode)?,
                        OperandValue::Memory(m) => memory(f, m, i)?,
                        OperandValue::Immediate(v) if kind == p::PCRelImm => num(f, v as u64)?,
                        OperandValue::Immediate(v) => {
                            f.write_char('$')?;
                            if matches!(i.id, Id::LCALL | Id::LJMP) {
                                write!(f, "{:#x}", v as u64)?;
                            } else if matches!(
                                i.id,
                                Id::MOV | Id::MOVABS | Id::AND | Id::OR | Id::XOR
                            ) || v == i64::MIN
                            {
                                num(f, v as u64)?;
                            } else {
                                if v < 0 {
                                    f.write_char('-')?;
                                }
                                num(f, v.unsigned_abs())?;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn register(f: &mut impl fmt::Write, r: Register, mode: Mode) -> fmt::Result {
    write!(f, "%{}", r.name_in(mode).unwrap_or("?"))
}
fn memory(f: &mut impl fmt::Write, m: Memory, ins: &Instruction) -> fmt::Result {
    let mode = ins.mode;
    if let Some(seg) = m.segment {
        register(f, seg, mode)?;
        f.write_char(':')?;
    }
    let empty_sib = ins.address_size == 32 && ins.encoding.sib_scale != 0 && mode != Mode::X64;
    if m.base.is_none() && m.index.is_none() && !empty_sib {
        let v = if m.displacement < 0 {
            mask(m.displacement, mode.bits())
        } else {
            m.displacement
        };
        return num(f, v as u64);
    }
    if m.displacement != 0 {
        if m.displacement < 0 {
            f.write_char('-')?;
        }
        num(f, m.displacement.unsigned_abs())?;
    }
    f.write_char('(')?;
    if let Some(r) = m.base {
        register(f, r, mode)?
    }
    if let Some(r) = m.index.filter(|&r| r != Register::EIZ) {
        f.write_str(", ")?;
        register(f, r, mode)?;
        if m.scale != 1 {
            write!(f, ", {}", m.scale)?;
        }
    }
    f.write_char(')')
}

impl fmt::Display for FormattedInstruction<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.syntax == Syntax::Intel {
            return self.instruction.fmt(f);
        }
        f.write_str(&self.mnemonic())?;
        if self.instruction.att.0[4] != 0 {
            f.write_str(" ")?;
        }
        self.write_operands(f)
    }
}
