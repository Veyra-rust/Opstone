//! The 5.x x86 printers concatenate template text directly. Their numeric
//! fields, AT&T register fields and instruction prefixes call vsnprintf.
use super::*;
use opstone::x86::{
    AssemblyPart, ImmediateStyle, Instruction, InstructionId as Id, Memory, Mode, Register, Syntax,
    X86,
};
use std::{ffi::CString, fmt::Write};

fn masked(n: i64, width: u16) -> u64 {
    if (1..64).contains(&width) {
        n as u64 & ((1u64 << width) - 1)
    } else {
        n as u64
    }
}

enum Output<'a> {
    Hook(&'a mut Stream),
    Text(&'a mut String),
}
impl Output<'_> {
    fn literal(&mut self, text: &str) {
        match self {
            Self::Hook(out) => out.literal(text.as_bytes()),
            Self::Text(out) => out.push_str(text),
        }
    }
    fn register(&mut self, name: &str) {
        match self {
            Self::Hook(out) => {
                let name = CString::new(name).expect("generated register name");
                emit!(out, c"%%%s", name.as_ptr());
            }
            Self::Text(out) => {
                out.push('%');
                out.push_str(name);
            }
        }
    }
    fn number(
        &mut self,
        value: u64,
        front: &str,
        radix_prefix: &str,
        hex: bool,
        tail: &str,
        wide: bool,
    ) {
        match self {
            Self::Hook(out) => {
                let len = if !wide {
                    ""
                } else if hex64() == c"0x%lx" {
                    "l"
                } else {
                    "ll"
                };
                let conv = if hex { 'x' } else { 'u' };
                let format = CString::new(format!("{front}{radix_prefix}%{len}{conv}{tail}"))
                    .expect("numeric format");
                if wide {
                    emit!(out, format, value);
                } else {
                    emit!(out, format, value as u32);
                }
            }
            Self::Text(out) => {
                out.push_str(front);
                out.push_str(radix_prefix);
                if hex {
                    let _ = write!(out, "{value:x}");
                } else {
                    let _ = write!(out, "{value}");
                }
                out.push_str(tail);
            }
        }
    }
}
struct Printer<'a> {
    ins: &'a Instruction,
    mode: Mode,
    mode_mask: u32,
    att: bool,
    masm: bool,
    unsigned: bool,
}

impl Printer<'_> {
    fn reg(&self, out: &mut Output<'_>, name: &str, fixed: bool) {
        if self.att && !fixed {
            out.register(name);
        } else {
            if self.att {
                out.literal("%");
            }
            out.literal(name);
        }
    }

    fn number(&self, out: &mut Output<'_>, v: u64, prefix: &str, hex: bool, wide: bool) {
        let (radix, tail) = if !hex {
            ("", "")
        } else if self.masm {
            // need_zero_prefix is passed the original signed value, including
            // for a conversion whose argument is its positive magnitude.
            let zero = if prefix.ends_with('-') || v >> ((v.ilog2() / 4) * 4) >= 10 {
                "0"
            } else {
                ""
            };
            (zero, "h")
        } else {
            ("0x", "")
        };
        out.number(v, prefix, radix, hex, tail, wide);
    }

    fn imm(&self, out: &mut Output<'_>, value: i64, width: u16, style: ImmediateStyle) {
        let id = self.ins.id;
        let dollar = self.att && style != ImmediateStyle::Address;
        let always_hex = dollar && matches!(id, Id::LCALL | Id::LJMP | Id::JMP);
        let is_mov = matches!(id, Id::MOV | Id::MOVABS);
        let logical = matches!(id, Id::AND | Id::OR | Id::XOR);
        let positive = style != ImmediateStyle::Operand
            || self.unsigned
            || logical
            || is_mov
            || matches!(
                id,
                Id::LCALL | Id::LJMP | Id::IN | Id::OUT | Id::INT | Id::RET | Id::RETF
            );
        let first = self
            .ins
            .operands
            .first()
            .filter(|o| !matches!(o.value, opstone::x86::OperandValue::Immediate(_)))
            .map_or(64, |o| o.width);
        let v = if !positive && value < 0 {
            value.unsigned_abs()
        } else if value < 0 && style == ImmediateStyle::Operand && !(dollar && is_mov) {
            masked(
                value,
                if logical {
                    width
                } else if self.att {
                    self.ins.immediate_width().unwrap_or(64)
                } else {
                    first
                },
            )
        } else {
            value as u64
        };
        if value == i64::MIN && (!positive || self.masm) {
            out.literal(if self.masm {
                "8000000000000000h"
            } else if dollar {
                "$0x8000000000000000"
            } else {
                "0x8000000000000000"
            });
            return;
        }
        let negative = value < 0 && !positive;
        let prefix = match (dollar, negative) {
            (true, true) => "$-",
            (true, false) => "$",
            (false, true) => "-",
            _ => "",
        };
        let hex = always_hex || (v > 9 && !(dollar && is_mov && value < 0));
        let small = dollar
            && (style == ImmediateStyle::UnsignedByte
                || matches!(id, Id::IN | Id::OUT | Id::INT | Id::RET | Id::RETF)
                || (logical && v <= 9));
        self.number(out, v, prefix, hex, !small);
    }

    fn memory(&self, out: &mut Output<'_>, m: Memory, prefix: &str, offset: bool, fixed_es: bool) {
        out.literal(prefix);
        if let Some(r) = m.segment {
            self.reg(out, r.name_in(self.mode).unwrap_or("?"), fixed_es);
            out.literal(":");
        }
        let index = m.index.filter(|&r| r != Register::EIZ);
        let empty_sib = self.att
            && self.ins.address_size == 32
            && self.ins.encoding.sib_scale != 0
            && self.mode != Mode::X64;
        let has_reg = m.base.is_some() || index.is_some() || empty_sib;
        let absolute = |s: &mut Output<'_>| {
            let v = if m.displacement < 0 {
                match self.mode_mask {
                    2 => masked(m.displacement, 16),
                    4 => masked(m.displacement, 32),
                    8 => m.displacement as u64,
                    // The release has zero masks at indices 0 and 6. Its
                    // nine-element table has no value for larger combined modes.
                    _ => 0,
                }
            } else {
                m.displacement as u64
            };
            if self.masm && v == 1 << 63 {
                s.literal("8000000000000000h");
            } else if v == 0 && !offset && !(self.att && m.displacement < 0) {
                s.literal("0");
            } else {
                self.number(s, v, "", v > 9 || (self.att && m.displacement < 0), true);
            }
        };
        if self.att {
            if !has_reg {
                absolute(out);
                return;
            }
            if m.displacement != 0 {
                // The generic 5.x printInt64 treats the C ABI's LONG_MIN as
                // already unsigned (including 32-bit long on Windows).
                let v = if i128::from(m.displacement) == i128::from(std::ffi::c_long::MIN) {
                    m.displacement as u64
                } else {
                    m.displacement.unsigned_abs()
                };
                self.number(
                    out,
                    v,
                    if m.displacement < 0 { "-" } else { "" },
                    v > 9,
                    true,
                );
            }
            out.literal("(");
        } else {
            out.literal("[");
        }
        if let Some(r) = m.base {
            self.reg(out, r.name_in(self.mode).unwrap_or("?"), false);
        }
        if let Some(r) = index {
            if self.att {
                out.literal(", ");
            } else if m.base.is_some() {
                out.literal(" + ");
            }
            self.reg(out, r.name_in(self.mode).unwrap_or("?"), false);
            if m.scale != 1 {
                out.number(
                    u64::from(m.scale),
                    if self.att { ", " } else { "*" },
                    "",
                    false,
                    "",
                    false,
                );
            }
        }
        if self.att {
            out.literal(")");
        } else {
            if !has_reg {
                absolute(out);
            } else if m.displacement != 0 {
                out.literal(if m.displacement < 0 { " - " } else { " + " });
                let v = m.displacement.unsigned_abs();
                self.number(out, v, "", v > 9, true);
            }
            out.literal("]");
        }
    }
}

pub(crate) fn decode_mode(mask: u32) -> Mode {
    if mask & 2 != 0 {
        Mode::X16
    } else if mask & 4 != 0 {
        Mode::X32
    } else {
        Mode::X64
    }
}
pub(crate) fn instruction(
    bytes: &[u8],
    pc: u64,
    mode_mask: u32,
    syntax: usize,
) -> Option<Instruction> {
    let mut i = X86::new(decode_mode(mode_mask))
        .decode_capstone5_mask(bytes, pc, mode_mask)
        .ok()?;
    // Stable COMISDrm's Intel memory operand has a size of 128 bits.
    if i.raw_opcode() == 713 && syntax != 2 {
        i.operands.get_mut(1)?.width = 128;
    }
    Some(i)
}

pub(crate) fn operand_text(
    i: &Instruction,
    mode_mask: u32,
    syntax: usize,
    unsigned: bool,
) -> String {
    let mut text = String::new();
    Printer::new(i, mode_mask, syntax, unsigned).operands(&mut Output::Text(&mut text));
    text
}

impl<'a> Printer<'a> {
    fn new(ins: &'a Instruction, mode_mask: u32, syntax: usize, unsigned: bool) -> Self {
        Self {
            ins,
            mode: decode_mode(mode_mask),
            mode_mask,
            att: syntax == 2,
            masm: syntax == 4,
            unsigned,
        }
    }
    fn operands(&self, out: &mut Output<'_>) {
        let syntax = if self.att { Syntax::Att } else { Syntax::Intel };
        self.ins
            .display_with(syntax)
            .visit_assembly(|part| match part {
                AssemblyPart::Literal(v) => out.literal(v),
                AssemblyPart::Register { name, fixed } => self.reg(out, name, fixed),
                AssemblyPart::Immediate {
                    value,
                    width,
                    style,
                } => self.imm(out, value, width, style),
                AssemblyPart::Memory {
                    value,
                    prefix,
                    absolute_offset,
                    fixed_es,
                } => self.memory(out, value, prefix, absolute_offset, fixed_es),
            });
    }
}

pub(super) fn render(out: &mut Stream, cfg: &crate::Config, r: &Record, bytes: &[u8], pc: u64) {
    let Some(ins) = instruction(bytes, pc, cfg.mode, cfg.syntax) else {
        return;
    };
    let mut name = r.mnemonic.as_str();
    while let Some((prefix, rest)) = [
        ("xacquire lock ", c"xacquire|lock|"),
        ("xrelease lock ", c"xrelease|lock|"),
        ("lock ", c"lock|"),
        ("xacquire ", c"xacquire|"),
        ("xrelease ", c"xrelease|"),
        ("repne ", c"repne|"),
        ("repe ", c"repe|"),
        ("repz ", c"repz|"),
        ("rep ", c"rep|"),
        ("bnd ", c"bnd|"),
        ("notrack ", c"notrack|"),
    ]
    .into_iter()
    .find_map(|(p, f)| name.strip_prefix(p).map(|rest| (f, rest)))
    {
        emit!(out, prefix);
        name = rest;
    }
    out.literal(name.as_bytes());
    out.literal(b"\t");
    Printer::new(&ins, cfg.mode, cfg.syntax, cfg.unsigned).operands(&mut Output::Hook(out));
}
