//! BPFDisassembler.c, BPFMapping.c and BPFInstPrinter.c, translated from 5.0.9.
//! The classic encoding has a 16-bit opcode. The extended encoding stores the
//! destination in the low nibble in both endian modes of this reference.
use super::{
    Bpf, Group, Instruction, InstructionId as Id, Mode, Operand, OperandValue as V, Register as R,
};
use crate::{Access, DecodeError, Endian};

struct Encoding {
    op: u16,
    dst: u8,
    src: u8,
    offset: u16,
    jt: u8,
    jf: u8,
    k: u64,
    extended: bool,
}
type Decoded = (Id, Group, Option<R>, Option<R>);

fn value(v: V) -> Operand {
    Operand {
        value: v,
        access: Access::default(),
    }
}
fn reg(r: R, access: Access) -> Operand {
    Operand {
        value: V::Register(r),
        access,
    }
}
fn memory(base: Option<R>, displacement: u32) -> Operand {
    value(V::Memory { base, displacement })
}
fn ebpf_reg(n: u64, access: Access) -> Option<R> {
    let last = if access.writes() { 9 } else { 10 };
    (n <= last).then(|| R(R::R0.0 + n as u8))
}
impl Encoding {
    fn class(&self) -> u16 {
        self.op & 7
    }
    fn register_source(&self) -> bool {
        self.op & 8 != 0
    }
    fn source(&self) -> Option<Operand> {
        if !self.register_source() {
            return Some(value(V::Immediate(self.k)));
        }
        let r = if self.extended {
            ebpf_reg(self.src.into(), Access::READ)?
        } else {
            R::X
        };
        Some(reg(r, Access::READ))
    }
    fn load(&self, ops: &mut Vec<Operand>) -> Option<Decoded> {
        let indexed = self.class() == 1;
        let size = ((self.op >> 3) & 3) as u8;
        let mode = self.op & 0xe0;
        let id = Id((if indexed { Id::LDXW } else { Id::LDW }).0 + size);
        let k = self.k as u32;
        if !self.extended {
            if size == 3 || (size > 0 && (indexed || !matches!(mode, 0x20 | 0x40))) {
                return None;
            }
            ops.push(match mode {
                0 => value(V::Immediate(self.k)),
                0x80 => value(V::PacketLength),
                0x60 => value(V::ScratchMemory(k)),
                0x20 if !indexed => memory(None, k),
                0x40 if !indexed => memory(Some(R::X), k),
                0xa0 if indexed => value(V::HeaderLength(k)),
                _ => return None,
            });
            return Some((
                id,
                Group::Load,
                None,
                Some(if indexed { R::X } else { R::A }),
            ));
        }
        let mut write = None;
        match (indexed, mode) {
            (false, 0) if self.op == 0x18 => {
                ops.push(reg(
                    ebpf_reg(self.dst.into(), Access::WRITE)?,
                    Access::WRITE,
                ));
                ops.push(value(V::Immediate(self.k)));
            }
            (false, 0x20 | 0x40) => {
                let base = if mode == 0x40 {
                    Some(ebpf_reg(self.src.into(), Access::READ)?)
                } else {
                    None
                };
                ops.push(memory(base, k));
                write = Some(R::R0);
            }
            (true, 0x60) => {
                ops.push(reg(
                    ebpf_reg(self.dst.into(), Access::WRITE)?,
                    Access::WRITE,
                ));
                ops.push(memory(
                    Some(ebpf_reg(self.src.into(), Access::READ)?),
                    self.offset.into(),
                ));
            }
            _ => return None,
        }
        Some((id, Group::Load, None, write))
    }
    fn store(&self, ops: &mut Vec<Operand>) -> Option<Decoded> {
        let indexed = self.class() == 3;
        let size = ((self.op >> 3) & 3) as u8;
        let id = Id((if indexed { Id::STXW } else { Id::STW }).0 + size);
        if !self.extended {
            if self.op != (self.class() | 0x60) {
                return None;
            }
            ops.push(value(V::ScratchMemory(self.k as u32)));
            return Some((
                id,
                Group::Store,
                Some(if indexed { R::X } else { R::A }),
                None,
            ));
        }
        let id = match self.op & 0xe0 {
            0x60 => id,
            0xc0 if indexed && size == 0 => Id::XADDW,
            0xc0 if indexed && size == 3 => Id::XADDDW,
            _ => return None,
        };
        ops.push(memory(
            Some(ebpf_reg(self.dst.into(), Access::READ)?),
            self.offset.into(),
        ));
        ops.push(if indexed {
            reg(ebpf_reg(self.src.into(), Access::READ)?, Access::READ)
        } else {
            value(V::Immediate(self.k))
        });
        Some((id, Group::Store, None, None))
    }
    fn alu(&self, ops: &mut Vec<Operand>) -> Option<Decoded> {
        let op = ((self.op >> 4) & 15) as u8;
        let wide = self.class() == 7;
        if !self.extended {
            if op > 10 {
                return None;
            }
            if op != 8 {
                ops.push(self.source()?);
            }
            return Some((Id(Id::ADD.0 + op), Group::Alu, Some(R::A), Some(R::A)));
        }
        ops.push(reg(
            ebpf_reg(self.dst.into(), Access::READ_WRITE)?,
            Access::READ_WRITE,
        ));
        let id = match op {
            13 if !wide => {
                let order = if self.register_source() {
                    Id::BE16
                } else {
                    Id::LE16
                };
                let index = match self.k {
                    16 => 0,
                    32 => 1,
                    64 => 2,
                    _ => return None,
                };
                Id(order.0 + index)
            }
            0..=12 => {
                if op != 8 {
                    ops.push(self.source()?);
                }
                Id((if wide { Id::ADD64 } else { Id::ADD }).0 + op)
            }
            _ => return None,
        };
        Some((id, Group::Alu, None, None))
    }
    fn jump(&self, ops: &mut Vec<Operand>) -> Option<Decoded> {
        let op = ((self.op >> 4) & 15) as u8;
        if !self.extended {
            if op > 4 {
                return None;
            }
            if op == 0 {
                ops.push(value(V::Offset(self.k as u32)));
            } else {
                ops.push(self.source()?);
                ops.push(value(V::Offset(self.jt.into())));
                ops.push(value(V::Offset(self.jf.into())));
            }
            return Some((
                Id(Id::JMP.0 + op),
                Group::Jump,
                (op != 0).then_some(R::A),
                None,
            ));
        }
        let (id, group, implicit_read) = match op {
            0 if !self.register_source() => {
                ops.push(value(V::Offset(self.offset.into())));
                (Id::JMP, Group::Jump, None)
            }
            8 if self.register_source() => {
                ops.push(reg(ebpf_reg(self.k, Access::READ)?, Access::READ));
                (Id::CALLX, Group::Call, None)
            }
            8 => {
                ops.push(value(V::Immediate(self.k)));
                (Id::CALL, Group::Call, None)
            }
            9 if !self.register_source() => (Id::EXIT, Group::Return, Some(R::R0)),
            1..=7 | 10..=13 => {
                ops.push(reg(ebpf_reg(self.dst.into(), Access::READ)?, Access::READ));
                ops.push(self.source()?);
                ops.push(value(V::Offset(self.offset.into())));
                let base = if op < 8 { Id::JMP.0 } else { Id::JLT.0 - 10 };
                (Id(base + op), Group::Jump, None)
            }
            _ => return None,
        };
        Some((id, group, implicit_read, None))
    }
    fn decode(&self, ops: &mut Vec<Operand>) -> Option<Decoded> {
        match self.class() {
            0 | 1 => self.load(ops),
            2 | 3 => self.store(ops),
            4 => self.alu(ops),
            5 => self.jump(ops),
            6 if !self.extended => {
                ops.push(match self.op & 0x18 {
                    0 => value(V::Immediate(self.k)),
                    8 => reg(R::X, Access::READ),
                    16 => reg(R::A, Access::READ),
                    _ => return None,
                });
                Some((Id::RET, Group::Return, None, None))
            }
            7 if self.extended => self.alu(ops),
            7 if self.op == 7 => Some((Id::TAX, Group::Misc, Some(R::A), Some(R::X))),
            7 if self.op == 0x87 => Some((Id::TXA, Group::Misc, Some(R::X), Some(R::A))),
            _ => None,
        }
    }
}
pub(super) fn instruction(
    backend: Bpf,
    bytes: &[u8],
    address: u64,
) -> Result<Instruction, DecodeError> {
    let truncated = |needed| DecodeError::Truncated {
        address,
        needed,
        available: bytes.len(),
    };
    let raw: &[u8; 8] = bytes.first_chunk().ok_or_else(|| truncated(8))?;
    let half = |a: [u8; 2]| match backend.endian {
        Endian::Little => u16::from_le_bytes(a),
        Endian::Big => u16::from_be_bytes(a),
    };
    let word = |a: [u8; 4]| match backend.endian {
        Endian::Little => u32::from_le_bytes(a),
        Endian::Big => u32::from_be_bytes(a),
    };
    let extended = backend.mode == Mode::Extended;
    let op = if extended {
        u16::from(raw[0])
    } else {
        half([raw[0], raw[1]])
    };
    let mut k = u64::from(word([raw[4], raw[5], raw[6], raw[7]]));
    let size = if extended && op == 0x18 {
        let tail: &[u8; 8] = bytes[8..].first_chunk().ok_or_else(|| truncated(16))?;
        k |= u64::from(word([tail[4], tail[5], tail[6], tail[7]])) << 32;
        16
    } else {
        8
    };
    let encoding = Encoding {
        op,
        dst: raw[1] & 15,
        src: raw[1] >> 4,
        offset: half([raw[2], raw[3]]),
        jt: raw[2],
        jf: raw[3],
        k,
        extended,
    };
    let mut operands = Vec::with_capacity(3);
    let (id, group, implicit_read, implicit_write) = encoding
        .decode(&mut operands)
        .ok_or(DecodeError::Invalid { address })?;
    Ok(Instruction {
        address,
        size,
        id,
        operands,
        group,
        mode: backend.mode,
        implicit_read,
        implicit_write,
    })
}
