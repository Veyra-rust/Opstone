//! Native M680X decoding for the ten processor profiles supported by Capstone 5.0.9.
use crate::{Access, Backend, DecodeError, InstructionSize};
use std::fmt;
mod addressing;
mod format;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct InstructionId(pub u16);
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct Register(pub u8);
use InstructionId as Id;
use Register as R;
struct Props {
    group: u8,
    access: u8,
    regs: [Register; 2],
    cc: bool,
    extra: &'static [(Register, u8)],
}
struct Tables {
    pages: &'static [(u8, &'static [u16; 256])],
    sizes: &'static [u8; 22],
}
#[derive(Clone, Copy)]
struct Entry(Id, [Handler; 2]);
include!("tables.rs");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Cpu {
    Hd6301 = 1,
    Hd6309,
    M6800,
    M6801,
    M6805,
    M6808,
    M6809,
    M6811,
    Cpu12,
    Hcs08,
}
impl Cpu {
    pub fn from_mode(mode: u32) -> Option<Self> {
        if mode & !0x7fe != 0 {
            return None;
        }
        [
            Self::M6800,
            Self::M6801,
            Self::M6805,
            Self::M6808,
            Self::Hcs08,
            Self::M6809,
            Self::Hd6301,
            Self::Hd6309,
            Self::M6811,
            Self::Cpu12,
        ]
        .into_iter()
        .find(|c| mode & (1 << (*c as u8)) != 0)
    }
    fn tables(self) -> &'static Tables {
        match self {
            Self::Hd6301 => &CPU_6301,
            Self::Hd6309 => &CPU_6309,
            Self::M6800 => &CPU_6800,
            Self::M6801 => &CPU_6801,
            Self::M6805 => &CPU_6805,
            Self::M6808 => &CPU_6808,
            Self::M6809 => &CPU_6809,
            Self::M6811 => &CPU_6811,
            Self::Cpu12 => &CPU_CPU12,
            Self::Hcs08 => &CPU_HCS08,
        }
    }
    fn reg_size(self, r: R) -> u8 {
        self.tables().sizes[r.0 as usize]
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct Indexed {
    pub base: Register,
    pub offset_register: Register,
    pub offset: i16,
    pub offset_address: u16,
    pub offset_bits: u8,
    pub increment: i8,
    pub indirect: bool,
    pub omit_comma: bool,
    pub post_increment: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperandValue {
    Register(Register),
    Immediate(i32),
    Indexed(Indexed),
    Relative { address: u16, offset: i16 },
    Extended { address: u16, indirect: bool },
    Direct(u8),
    Constant(u8),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Operand {
    pub value: OperandValue,
    pub size: u8,
    pub access: Access,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    /// Stable public ID for the opcode (before postbyte-dependent mnemonic selection).
    pub id: Id,
    /// Identity after decoding the postbyte. ILLGL renders as the one-byte fcb directive.
    pub decoded_id: Id,
    pub operands: Vec<Operand>,
    pub registers_read: Vec<R>,
    pub registers_written: Vec<R>,
    pub groups: Vec<u8>,
    /// Number of leading register operands incorporated in the mnemonic.
    pub mnemonic_operands: u8,
    pub cpu: Cpu,
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        self.size.into()
    }
}
impl Instruction {
    fn new(cpu: Cpu, pc: u64, id: Id) -> Self {
        Self {
            cpu,
            address: pc,
            size: 1,
            id,
            decoded_id: id,
            operands: Vec::new(),
            registers_read: Vec::new(),
            registers_written: Vec::new(),
            groups: Vec::new(),
            mnemonic_operands: 0,
        }
    }
    fn group(&mut self, n: u8) {
        if n != 0 {
            self.groups.push(n);
        }
    }
    fn operand(&mut self, v: OperandValue, size: u8) {
        self.operands.push(Operand {
            value: v,
            size,
            access: Access(0),
        })
    }
    fn reg(&mut self, r: R) {
        self.operand(OperandValue::Register(r), self.cpu.reg_size(r))
    }
    fn reg_access(&mut self, r: R, access: u8) {
        if r != R::INVALID {
            if access & 1 != 0 && !self.registers_read.contains(&r) {
                self.registers_read.push(r);
            }
            if access & 2 != 0 && !self.registers_written.contains(&r) {
                self.registers_written.push(r);
            }
        }
    }
    fn op_size(&self) -> u8 {
        match self.decoded_id {
            Id::JMP | Id::JSR => 0,
            Id::DIVD | Id::AIS | Id::AIX => 1,
            Id::DIVQ | Id::MOVW => 2,
            Id::EMACS => 4,
            _ => self
                .operands
                .first()
                .filter(|x| matches!(x.value, OperandValue::Register(_)))
                .map_or(1, |x| x.size),
        }
    }
    fn finish(&mut self) {
        let p = &PROPS[self.decoded_id.0 as usize];
        self.group(p.group);
        let bit_op = matches!(self.cpu, Cpu::M6805 | Cpu::M6808 | Cpu::Hcs08)
            && matches!(self.decoded_id, Id::BSET | Id::BCLR);
        if p.cc && !bit_op {
            self.reg_access(R::CC, 3)
        }
        let access = if bit_op { 0xfd } else { p.access };
        let field = |index: usize| (access >> (2 * index.min(3))) & 3;
        for n in 0..self.operands.len() {
            let a = field(n);
            match self.operands[n].value {
                OperandValue::Register(r) => self.reg_access(r, a),
                OperandValue::Indexed(idx) => {
                    self.reg_access(idx.base, 1);
                    let high_x = idx.base == R::X && self.cpu.reg_size(R::H) != 0;
                    if high_x {
                        self.reg_access(R::H, 1)
                    }
                    self.reg_access(idx.offset_register, 1);
                    if idx.increment != 0 {
                        self.reg_access(idx.base, 2);
                        if high_x {
                            self.reg_access(R::H, 2)
                        }
                    }
                }
                _ => (),
            }
            self.operands[n].access = Access(field(
                n + usize::from(self.decoded_id == Id::MULD && n >= 1),
            ));
        }
        for &(mut r, a) in p.extra {
            if self.cpu.reg_size(r) == 0 {
                if self.decoded_id != Id::MUL {
                    continue;
                }
                r = R::X;
            }
            self.reg_access(r, a)
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct M680x {
    pub cpu: Cpu,
}
impl M680x {
    pub const fn new(cpu: Cpu) -> Self {
        Self { cpu }
    }
}
struct Cursor<'a> {
    bytes: &'a [u8],
    base: u16,
    pos: usize,
}
impl Cursor<'_> {
    fn available(&self, pos: usize) -> bool {
        pos < self.bytes.len() && usize::from(self.base) + pos <= 65535
    }
    fn peek(&self, pos: usize) -> Option<u8> {
        self.available(pos).then(|| self.bytes[pos])
    }
    fn byte(&mut self) -> u8 {
        let v = self.peek(self.pos).unwrap_or(0);
        self.pos += 1;
        v
    }
    fn word(&mut self) -> u16 {
        let v = self
            .bytes
            .get(self.pos..self.pos + 2)
            .filter(|_| self.available(self.pos))
            .map_or(0, |s| u16::from_be_bytes([s[0], s[1]]));
        self.pos += 2;
        v
    }
    fn pc(&self) -> u16 {
        self.base.wrapping_add(self.pos as u16)
    }
}
impl Backend for M680x {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        let first = *bytes.first().ok_or(DecodeError::Truncated {
            address,
            needed: 1,
            available: 0,
        })?;
        // The stable architecture uses a 16-bit code window and memory bus.
        let window = &bytes[..usize::from(bytes.len() as u16)];
        let first = if window.is_empty() { 0 } else { first };
        let mut c = Cursor {
            bytes: window,
            base: address as u16,
            pos: 1,
        };
        let pages = self.cpu.tables().pages;
        let subpage = pages.iter().skip(1).find(|(prefix, _)| *prefix == first);
        let (code, entry) = if let Some((_, p)) = subpage {
            let key = c.peek(1);
            c.pos += 1;
            (
                key.unwrap_or(0),
                key.map_or(ENTRIES[0], |k| ENTRIES[p[k as usize] as usize]),
            )
        } else {
            (first, ENTRIES[pages[0].1[first as usize] as usize])
        };
        let mut insn = Instruction::new(self.cpu, address, entry.0);
        let length = if entry.0 == Id::ILLGL || window.is_empty() {
            None
        } else {
            addressing::length(self.cpu, &c, entry.1)
        };
        let Some(len) = length else {
            insn.decoded_id = Id::ILLGL;
            insn.operand(OperandValue::Immediate(i32::from(first)), 1);
            return Ok(insn);
        };
        if len > bytes.len() {
            return Err(DecodeError::Truncated {
                address,
                needed: len,
                available: bytes.len(),
            });
        }
        insn.size = len as u8;
        for mut r in PROPS[entry.0 .0 as usize]
            .regs
            .into_iter()
            .take_while(|&r| r != R::INVALID)
        {
            if r == R::HX && self.cpu.reg_size(r) == 0 {
                r = R::X
            }
            insn.reg(r);
            insn.mnemonic_operands += 1;
        }
        for h in entry.1 {
            insn.handle(h, code, &mut c);
        }
        insn.finish();
        Ok(insn)
    }
}
