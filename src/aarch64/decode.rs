//! Table-driven, little-endian word decoder for AArch64. The caller handles byte order.
//! Decoder behavior and derived tables follow Capstone/LLVM. See the project notices.
#[rustfmt::skip]
mod tables;
mod operands;
use tables::{Helper, RegisterClass};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RawOperand {
    Reg(u16),
    Imm(i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Raw {
    pub opcode: u16,
    pub operands: Vec<RawOperand>,
    pub soft_fail: bool,
}

#[derive(Clone, Copy)]
enum Method {
    Reg(RegisterClass),
    Call(Helper),
}

fn bits(word: u32, start: u32, width: u32) -> u32 {
    (word >> start) & (u32::MAX >> (32 - width))
}

const DESCRIPTORS: &[u8] = include_bytes!("decode/descriptor.bin");

pub(crate) fn ties(opcode: u16) -> &'static [(u8, u8)] {
    tables::TIES[DESCRIPTORS[usize::from(opcode) * 2] as usize]
}

impl Raw {
    fn reg(&mut self, class: RegisterClass, value: u32) -> Option<()> {
        self.operands.push(RawOperand::Reg(class.decode(value)?));
        Some(())
    }

    fn imm(&mut self, value: impl Into<i64>) {
        self.operands.push(RawOperand::Imm(value.into()));
    }

    fn apply(&mut self, method: Method, value: u32) -> Option<()> {
        match method {
            Method::Reg(class) => self.reg(class, value),
            Method::Call(helper) => operands::apply(self, helper, value),
        }
    }

    fn finish(&mut self) -> Option<()> {
        let index = DESCRIPTORS[usize::from(self.opcode) * 2 + 1] as usize;
        for &(position, reg) in tables::IMPLICIT[index] {
            let value = if reg == 0 {
                RawOperand::Imm(0)
            } else {
                RawOperand::Reg(reg)
            };
            let position = usize::from(position);
            if position > self.operands.len() {
                return None;
            }
            self.operands.insert(position, value);
        }
        if matches!(self.opcode, tables::LDR_ZA | tables::STR_ZA) {
            self.operands.push(*self.operands.get(2)?);
        }
        Some(())
    }
}

fn decode_operands(opcode: u16, recipe: usize, word: u32, soft_fail: bool) -> Option<Raw> {
    let actions = tables::RECIPES[recipe];
    let mut raw = Raw {
        opcode,
        operands: Vec::with_capacity(actions.len().max(4)),
        soft_fail,
    };
    for &(method, field) in actions {
        raw.apply(method, tables::extract(field, word))?;
    }
    raw.finish()?;
    Some(raw)
}

struct Cursor<'a> {
    code: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    fn byte(&mut self) -> u32 {
        let value = self.code[self.pos];
        self.pos += 1;
        u32::from(value)
    }

    fn uleb(&mut self) -> u32 {
        let mut result = 0;
        let mut shift = 0;
        loop {
            let byte = self.byte();
            result |= (byte & 0x7f) << shift;
            if byte < 0x80 {
                return result;
            }
            shift += 7;
        }
    }

    fn skip_if(&mut self, condition: bool) {
        let offset = self.byte() | (self.byte() << 8) | (self.byte() << 16);
        if condition {
            self.pos += offset as usize;
        }
    }

    fn extract(&mut self, word: u32) -> u32 {
        bits(word, self.byte(), self.byte())
    }
}

fn traverse(table: &[u8], word: u32, apple: bool) -> Option<Raw> {
    let mut cursor = Cursor {
        code: table,
        pos: 0,
    };
    let mut field = 0;
    let mut soft_fail = false;
    loop {
        match cursor.byte() {
            1 => field = cursor.extract(word),
            2 => {
                let expected = cursor.uleb();
                cursor.skip_if(expected != field);
            }
            3 => {
                let observed = cursor.extract(word);
                let expected = cursor.uleb();
                cursor.skip_if(observed != expected);
            }
            4 => {
                // Predicates 0 through 2 guard the three proprietary Apple features.
                let predicate = cursor.uleb();
                cursor.skip_if(predicate < 3 && !apple);
            }
            op @ (5 | 6) => {
                let opcode = cursor.uleb() as u16;
                let recipe = cursor.uleb() as usize;
                let result = decode_operands(opcode, recipe, word, soft_fail);
                if op == 5 || result.is_some() {
                    return result;
                }
                cursor.skip_if(true);
                soft_fail = false;
            }
            7 => {
                let positive = cursor.uleb();
                let negative = cursor.uleb();
                soft_fail |= word & positive != 0 || !word & negative != 0;
            }
            8 => return None,
            _ => unreachable!("invalid generated AArch64 decoder opcode"),
        }
    }
}

pub(crate) fn decode(word: u32, _address: u64, apple: bool) -> Option<Raw> {
    traverse(include_bytes!("decode/primary.bin"), word, apple)
        .or_else(|| traverse(include_bytes!("decode/fallback.bin"), word, apple))
}
