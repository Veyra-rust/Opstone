//! Addressing-mode postbytes and operand extraction.
use super::*;
use Handler::*;
use OperandValue as V;

fn idx09_length(p: u8) -> Option<usize> {
    Some(match p & 0x9f {
        0x87 | 0x8a | 0x8e | 0x8f | 0x90 | 0x92 | 0x97 | 0x9a | 0x9e => return None,
        0x88 | 0x8c | 0x98 | 0x9c => 2,
        0x89 | 0x8d | 0x99 | 0x9d => 3,
        0x9f if p == 0x9f => 3,
        0x9f => return None,
        _ => 1,
    })
}
fn idx12_length(c: &Cursor<'_>, pos: usize, subset: bool) -> Option<usize> {
    let p = c.peek(pos)?;
    match p & 0xe7 {
        0xe0..=0xe3 if subset => None,
        0xe0 | 0xe1 => Some(2),
        0xe2 | 0xe3 => c.available(pos + 1).then_some(3),
        _ => Some(1),
    }
}
pub(super) fn length(cpu: Cpu, c: &Cursor<'_>, handlers: [Handler; 2]) -> Option<usize> {
    let mut pos = c.pos;
    for h in handlers {
        let n = match h {
            Imm32 => 4,
            Ext | Imm16 | Rel16 | Imm8rel | Opidxdr | IdxX16 | IdxS16 => 2,
            Rel8 | Dir | Rbits | Imm8 | IdxX | IdxXp | IdxY | IdxS | Index => 1,
            Inh | Illgl | IdxX0 | IdxX0p | Opidx => 0,
            Idx09 => idx09_length(c.peek(pos)?)?,
            Idx12 | Idx12s => {
                pos += idx12_length(c, pos, h == Idx12s)?;
                continue;
            }
            Exti12x | Imm16i12x | Imm8i12x => {
                pos += idx12_length(c, pos, false)?;
                if h == Imm8i12x {
                    1
                } else {
                    2
                }
            }
            Tfm | Rr09 | Rr12 | Bitmv | Loop => {
                let p = c.peek(pos)?;
                let valid = match h {
                    Tfm => p >> 4 <= 4 && p & 15 <= 4,
                    Rr09 => {
                        cpu != Cpu::M6809
                            || [p >> 4, p & 15]
                                .into_iter()
                                .all(|r| matches!(r,0..=5|8..=11))
                    }
                    Rr12 => p & 8 == 0,
                    Bitmv => p < 0xc0,
                    Loop => p < 0xc0 && !matches!(p & 7, 2 | 3),
                    _ => unreachable!(),
                };
                if !valid {
                    return None;
                }
                if matches!(h, Bitmv | Loop) {
                    2
                } else {
                    1
                }
            }
        };
        if n != 0 && !c.available(pos + n - 1) {
            return None;
        }
        pos += n;
    }
    Some(pos)
}

const PAIRS: [R; 16] = [
    R::D,
    R::X,
    R::Y,
    R::U,
    R::S,
    R::PC,
    R::W,
    R::V,
    R::A,
    R::B,
    R::CC,
    R::DP,
    R::ZERO,
    R::ZERO,
    R::E,
    R::F,
];
const CPU12_BASE: [R; 4] = [R::X, R::Y, R::S, R::PC];
fn signed5(p: u8) -> i16 {
    i16::from(((p << 3) as i8) >> 3)
}

impl Instruction {
    fn indexed(&mut self, v: Indexed) {
        self.operand(V::Indexed(v), self.op_size())
    }
    fn idx09(&mut self, c: &mut Cursor<'_>) {
        if matches!(self.decoded_id, Id::LEAX | Id::LEAY) {
            self.reg_access(R::CC, 3)
        }
        let p = c.byte();
        let mut x = Indexed {
            base: [R::X, R::Y, R::U, R::S][((p >> 5) & 3) as usize],
            ..Default::default()
        };
        if p & 0x80 == 0 {
            x.offset = signed5(p);
            x.offset_bits = 5;
            x.offset_address = c.pc().wrapping_add_signed(x.offset)
        } else {
            x.indirect = p & 0x10 != 0;
            match p & 15 {
                0 | 1 => {
                    x.increment = (p & 1) as i8 + 1;
                    x.post_increment = true;
                }
                2 | 3 => x.increment = -1 - (p & 1) as i8,
                4 => (),
                5 => x.offset_register = R::B,
                6 => x.offset_register = R::A,
                11 => x.offset_register = R::D,
                8 | 9 | 12 | 13 => {
                    x.offset_bits = if p & 1 == 0 { 8 } else { 16 };
                    x.offset = if x.offset_bits == 8 {
                        i16::from(c.byte() as i8)
                    } else {
                        c.word() as i16
                    };
                    if p & 4 != 0 {
                        x.base = R::PC;
                        // The stable 8-bit printer uses the next PC directly.
                        x.offset_address = if x.offset_bits == 8 {
                            c.pc()
                        } else {
                            c.pc().wrapping_add_signed(x.offset)
                        }
                    }
                }
                15 => {
                    let address = c.word();
                    self.operand(
                        V::Extended {
                            address,
                            indirect: true,
                        },
                        self.op_size(),
                    );
                    return;
                }
                _ => unreachable!("validated indexed mode"),
            }
        }
        self.indexed(x);
    }
    fn idx12(&mut self, c: &mut Cursor<'_>) {
        let p = c.byte();
        let mut x = Indexed {
            base: CPU12_BASE[(p >> 6) as usize],
            ..Default::default()
        };
        if p & 0x20 == 0 {
            x.offset = signed5(p);
            x.offset_address = c.pc().wrapping_add_signed(x.offset);
            x.offset_bits = 5;
        } else if p & 0xe0 == 0xe0 {
            x.base = CPU12_BASE[((p >> 3) & 3) as usize];
            match p & 7 {
                n @ 0..=3 => {
                    x.indirect = n == 3;
                    if n < 2 {
                        x.offset_bits = 9;
                        x.offset = i16::from(c.byte()) - i16::from(n) * 256
                    } else {
                        x.offset_bits = 16;
                        x.offset = c.word() as i16
                    }
                    if x.base == R::PC {
                        x.offset_address = c.pc().wrapping_add_signed(x.offset)
                    }
                }
                n => {
                    x.offset_register = [R::A, R::B, R::D, R::D][(n - 4) as usize];
                    x.indirect = n == 7;
                }
            }
        } else {
            let step = ((p << 4) as i8) >> 4;
            x.increment = if step >= 0 { step + 1 } else { step };
            x.post_increment = p & 16 != 0;
        }
        self.indexed(x)
    }
    fn rel(&mut self, c: &mut Cursor<'_>, wide: bool) {
        let offset = if wide {
            c.word() as i16
        } else {
            i16::from(c.byte() as i8)
        };
        self.operand(
            V::Relative {
                offset,
                address: c.pc().wrapping_add_signed(offset),
            },
            0,
        );
        self.group(7);
        if !matches!(
            self.decoded_id,
            Id::BRA | Id::BSR | Id::BRN | Id::LBRA | Id::LBSR | Id::LBRN
        ) {
            self.reg_access(R::CC, 1)
        }
    }
    fn imm(&mut self, c: &mut Cursor<'_>) {
        let size = self.op_size();
        let value = match size {
            2 => i32::from(c.word() as i16),
            4 => {
                let high = u32::from(c.word());
                ((high << 16) | u32::from(c.word())) as i32
            }
            _ => i32::from(c.byte() as i8),
        };
        self.operand(V::Immediate(value), size)
    }
    pub(super) fn handle(&mut self, h: Handler, opcode: u8, c: &mut Cursor<'_>) {
        match h {
            Inh | Illgl => (),
            Rel8 | Rel16 => self.rel(c, h == Rel16),
            Imm8 | Imm16 | Imm32 => self.imm(c),
            Imm8rel => {
                self.imm(c);
                self.rel(c, false);
            }
            Dir => self.operand(V::Direct(c.byte()), self.op_size()),
            Ext => self.operand(
                V::Extended {
                    address: c.word(),
                    indirect: false,
                },
                self.op_size(),
            ),
            Index => self.operand(V::Constant(c.byte()), 0),
            Opidx | Opidxdr => {
                self.operand(V::Constant((opcode >> 1) & 7), 0);
                if h == Opidxdr {
                    self.handle(Dir, opcode, c);
                    self.rel(c, false);
                    self.reg_access(R::CC, 3);
                }
            }
            IdxX | IdxY | IdxX0 | IdxS | IdxX16 | IdxS16 | IdxX0p | IdxXp => {
                let base = match h {
                    IdxY => R::Y,
                    IdxS | IdxS16 => R::S,
                    _ => R::X,
                };
                let (offset, offset_bits) = match h {
                    IdxX0 | IdxX0p => (0, 0),
                    IdxS16 => {
                        let pos = c.pos;
                        let v = c.word() as i16;
                        c.pos = pos;
                        (v, 16)
                    }
                    IdxX16 => (c.word() as i16, 16),
                    _ => (i16::from(c.byte()), 8),
                };
                let post_increment = matches!(h, IdxX0p | IdxXp);
                self.indexed(Indexed {
                    base,
                    offset,
                    offset_bits,
                    post_increment,
                    omit_comma: h == IdxX0p,
                    increment: i8::from(post_increment),
                    ..Default::default()
                })
            }
            Idx09 => self.idx09(c),
            Idx12 | Idx12s => self.idx12(c),
            Imm8i12x | Imm16i12x | Exti12x => {
                let n = self.operands.len();
                self.idx12(c);
                if h == Exti12x {
                    self.handle(Ext, opcode, c)
                } else {
                    self.imm(c)
                }
                self.operands.swap(n, n + 1);
            }
            Rr09 => {
                let p = c.byte();
                self.reg(PAIRS[(p >> 4) as usize]);
                self.reg(PAIRS[(p & 15) as usize]);
                if p & 15 == 5 {
                    self.group(1)
                }
            }
            Rr12 => {
                let p = c.byte();
                self.decoded_id = if p & 128 == 0 { Id::TFR } else { Id::EXG };
                const LOOKUP: [R; 8] = [R::A, R::B, R::CC, R::TMP3, R::D, R::X, R::Y, R::S];
                self.reg(LOOKUP[((p >> 4) & 7) as usize]);
                self.reg(if p & 7 == 3 {
                    R::TMP2
                } else {
                    LOOKUP[(p & 7) as usize]
                })
            }
            Rbits => {
                let p = c.byte();
                if matches!(self.decoded_id, Id::PULU | Id::PULS) && p & 128 != 0 {
                    self.group(3)
                }
                let other = if matches!(self.decoded_id, Id::PULU | Id::PSHU) {
                    R::S
                } else {
                    R::U
                };
                for (bit, r) in [R::CC, R::A, R::B, R::DP, R::X, R::Y, other, R::PC]
                    .into_iter()
                    .enumerate()
                {
                    if p & (1 << bit) != 0 {
                        self.reg(r)
                    }
                }
            }
            Bitmv => {
                let p = c.byte();
                self.reg([R::CC, R::A, R::B][(p >> 6) as usize]);
                self.operand(V::Constant((p >> 3) & 7), 0);
                self.operand(V::Constant(p & 7), 0);
                self.handle(Dir, opcode, c)
            }
            Tfm => {
                let p = c.byte();
                let n = (opcode & 3) as usize;
                for (reg, step) in [(p >> 4, [1, -1, 1, 0][n]), (p & 15, [1, -1, 0, 1][n])] {
                    self.indexed(Indexed {
                        base: PAIRS[reg as usize],
                        increment: step,
                        omit_comma: true,
                        post_increment: step != 0,
                        ..Default::default()
                    });
                }
                self.reg_access(R::W, 3)
            }
            Loop => {
                let p = c.byte();
                self.decoded_id =
                    [Id::DBEQ, Id::DBNE, Id::TBEQ, Id::TBNE, Id::IBEQ, Id::IBNE][(p >> 5) as usize];
                self.reg(
                    [R::A, R::B, R::INVALID, R::INVALID, R::D, R::X, R::Y, R::S][(p & 7) as usize],
                );
                let offset = i16::from(c.byte()) - if p & 16 != 0 { 256 } else { 0 };
                self.operand(
                    V::Relative {
                        offset,
                        address: c.pc().wrapping_add_signed(offset),
                    },
                    0,
                );
                self.group(7)
            }
        }
    }
}
