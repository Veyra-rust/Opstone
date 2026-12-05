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

fn traverse(table: &[u8], word: u32, apple: bool) -> Option<Raw> {
    crate::tablegen::traverse(
        table,
        word,
        |p| p >= 3 || apple,
        |opcode, recipe, soft| decode_operands(opcode, recipe, word, soft),
    )
}

pub(crate) fn decode(word: u32, _address: u64, apple: bool) -> Option<Raw> {
    traverse(include_bytes!("decode/primary.bin"), word, apple)
        .or_else(|| traverse(include_bytes!("decode/fallback.bin"), word, apple))
}
