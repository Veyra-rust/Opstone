//! Typed boundaries of the stable instruction writer, used by the C formatter adapter.
use super::{register_text, AddressExtra, Argument, Instruction, Piece, Print, Raw};
use std::ffi::CStr;
#[doc(hidden)]
pub enum WriterPart {
    Literal(&'static str),
    Register(&'static CStr, &'static str),
    Number32(i64),
    Number64(i64),
    Length(u64),
}
impl Instruction {
    #[doc(hidden)]
    pub fn visit_writer(&self, mut visit: impl FnMut(WriterPart)) {
        use WriterPart::*;
        let mut write = |piece: Piece| {
            let Piece::Arg(p, i) = piece else {
                if let Piece::Text(s) = piece {
                    visit(Literal(s));
                }
                return;
            };
            match Argument::from_raw(p, i, &self.raw) {
                Some(Argument::Raw(Raw::Reg(r))) => visit(Register(c"%%%s", register_text(r))),
                Some(Argument::Raw(Raw::Imm(n))) => visit(
                    if matches!(
                        p,
                        Print::S8ImmOperand
                            | Print::S16ImmOperand
                            | Print::S32ImmOperand
                            | Print::U6ImmOperand
                            | Print::U8ImmOperand
                            | Print::U16ImmOperand
                            | Print::U32ImmOperand
                    ) {
                        Number32(n)
                    } else {
                        Number64(n)
                    },
                ),
                Some(Argument::Address(a)) => {
                    visit(Number64(a.displacement));
                    match a.extra {
                        AddressExtra::Length(n) => {
                            visit(Length(n));
                            if a.reg != 0 {
                                visit(Register(c", %%%s", register_text(a.reg)));
                            }
                            visit(Literal(")"));
                        }
                        AddressExtra::LengthRegister(r) => {
                            visit(Literal("("));
                            visit(Register(c"%%%s", register_text(r)));
                            if a.reg != 0 {
                                visit(Register(c", %%%s", register_text(a.reg)));
                            }
                            visit(Literal(")"));
                        }
                        extra => {
                            let i = match extra {
                                AddressExtra::Index(i) => i,
                                _ => 0,
                            };
                            if a.reg != 0 {
                                visit(Literal("("));
                                if i != 0 {
                                    visit(Register(c"%%%s, ", register_text(i)));
                                }
                                visit(Register(c"%%%s)", register_text(a.reg)));
                            } else if i != 0 {
                                visit(Register(c"(%%%s)", register_text(i)));
                            }
                        }
                    }
                }
                None => {}
            }
        };
        for &piece in self.descriptor.name {
            write(piece);
        }
        if !self.descriptor.operands.is_empty() {
            write(Piece::Text("\t"));
        }
        for &piece in self.descriptor.operands {
            write(piece);
        }
    }
}
