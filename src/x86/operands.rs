//! Translate the selected UID's operand recipe into raw slots for the Intel layout.
use super::{
    encoding::Encoding,
    tables::{enc, ty, Record},
    DecodeError, Memory, Mode, OperandValue as Value, Register as R,
};

pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    address: u64,
    pub pos: usize,
    pub encoding: super::EncodingInfo,
}
impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], address: u64, e: &Encoding) -> Self {
        Self {
            bytes,
            address,
            pos: e.pos,
            encoding: super::EncodingInfo {
                prefix: e.prefix,
                opcode: e.opcode_bytes,
                rex: e.rex,
                ..Default::default()
            },
        }
    }
    pub fn invalid(&self) -> DecodeError {
        DecodeError::Invalid {
            address: self.address,
        }
    }
    fn take(&mut self, n: usize) -> Result<i64, DecodeError> {
        let end = self.pos + n;
        if end > 15 {
            return Err(self.invalid());
        }
        let data = self
            .bytes
            .get(self.pos..end)
            .ok_or(DecodeError::Truncated {
                address: self.address,
                needed: end,
                available: self.bytes.len(),
            })?;
        let mut buf = [0u8; 8];
        buf[..n].copy_from_slice(data);
        self.pos = end;
        Ok(i64::from_le_bytes(buf))
    }
}
fn signed(n: i64, bytes: usize) -> i64 {
    let shift = (8 - bytes) * 8;
    (n << shift) >> shift
}

const GPR8: [R; 16] = [
    R::AL,
    R::CL,
    R::DL,
    R::BL,
    R::SPL,
    R::BPL,
    R::SIL,
    R::DIL,
    R::R8B,
    R::R9B,
    R::R10B,
    R::R11B,
    R::R12B,
    R::R13B,
    R::R14B,
    R::R15B,
];
const GPR16: [R; 16] = [
    R::AX,
    R::CX,
    R::DX,
    R::BX,
    R::SP,
    R::BP,
    R::SI,
    R::DI,
    R::R8W,
    R::R9W,
    R::R10W,
    R::R11W,
    R::R12W,
    R::R13W,
    R::R14W,
    R::R15W,
];
const GPR32: [R; 16] = [
    R::EAX,
    R::ECX,
    R::EDX,
    R::EBX,
    R::ESP,
    R::EBP,
    R::ESI,
    R::EDI,
    R::R8D,
    R::R9D,
    R::R10D,
    R::R11D,
    R::R12D,
    R::R13D,
    R::R14D,
    R::R15D,
];
const GPR64: [R; 16] = [
    R::RAX,
    R::RCX,
    R::RDX,
    R::RBX,
    R::RSP,
    R::RBP,
    R::RSI,
    R::RDI,
    R::R8,
    R::R9,
    R::R10,
    R::R11,
    R::R12,
    R::R13,
    R::R14,
    R::R15,
];

fn gpr(bits: u16, code: u8, rex: u8) -> Option<R> {
    let group = match bits {
        8 if rex == 0 && (4..8).contains(&code) => {
            return Some([R::AH, R::CH, R::DH, R::BH][usize::from(code - 4)])
        }
        8 => &GPR8,
        16 => &GPR16,
        32 => &GPR32,
        64 => &GPR64,
        _ => return None,
    };
    group.get(usize::from(code)).copied()
}
fn reg(kind: u8, n: u8, e: &Encoding) -> Option<R> {
    let (first, count) = match kind {
        ty::R8 => return gpr(8, n, e.rex),
        ty::R16 => return gpr(16, n, e.rex),
        ty::R32 => return gpr(32, n, e.rex),
        ty::R64 => return gpr(64, n, e.rex),
        ty::Rv => return gpr(e.op_bits, n, e.rex),
        ty::SEGMENTREG if !e.stable && e.map == 0 && e.opcode == 0x8e && n & 7 == 1 => return None,
        ty::SEGMENTREG => {
            return [R::ES, R::CS, R::SS, R::DS, R::FS, R::GS]
                .get(usize::from(n & 7))
                .copied()
        }
        ty::ST => (R::ST0, 8),
        ty::MM64 => return Some(R(R::MM0.0 + u16::from(n & 7))),
        ty::BNDR => (R::BND0, 4),
        ty::VK => (R::K0, 8),
        ty::XMM | ty::MVSIBX => (R::XMM0, 32),
        ty::YMM | ty::MVSIBY => (R::YMM0, 32),
        ty::ZMM | ty::MVSIBZ => (R::ZMM0, 32),
        ty::CONTROLREG => (R::CR0, 16),
        ty::DEBUGREG => (R::DR0, 16),
        _ => return None,
    };
    (n < count).then_some(R(first.0 + u16::from(n)))
}
fn is_rm(k: u8) -> bool {
    (enc::RM..=enc::RM_CD8).contains(&k) || (enc::VSIB..=enc::VSIB_CD8).contains(&k)
}
fn scale(k: u8) -> i64 {
    match k {
        enc::RM_CD2 => 2,
        enc::RM_CD4 | enc::VSIB_CD4 => 4,
        enc::RM_CD8 | enc::VSIB_CD8 => 8,
        enc::RM_CD16 => 16,
        enc::RM_CD32 => 32,
        enc::RM_CD64 => 64,
        _ => 1,
    }
}
fn memory(
    r: &mut Reader,
    e: &Encoding,
    mode: Mode,
    mrm: u8,
    rm_spec: Option<&[u8; 2]>,
) -> Result<Memory, DecodeError> {
    let m = mrm >> 6;
    let rm = mrm & 7;
    let mut mem = Memory {
        segment: e.segment,
        ..Memory::default()
    };
    let mut displacement = match m {
        1 => 1,
        2 if e.addr_bits == 16 => 2,
        2 => 4,
        _ => 0,
    };
    let vsib = rm_spec.filter(|p| (enc::VSIB..=enc::VSIB_CD8).contains(&p[0]));
    if vsib.is_some() && (rm != 4 || e.addr_bits == 16) {
        return Err(r.invalid());
    }
    if e.addr_bits == 16 {
        let (b, i) = match rm {
            0 => (Some(R::BX), Some(R::SI)),
            1 => (Some(R::BX), Some(R::DI)),
            2 => (Some(R::BP), Some(R::SI)),
            3 => (Some(R::BP), Some(R::DI)),
            4 => (Some(R::SI), None),
            5 => (Some(R::DI), None),
            6 if m == 0 => {
                displacement = 2;
                (None, None)
            }
            6 => (Some(R::BP), None),
            _ => (Some(R::BX), None),
        };
        mem.base = b;
        mem.index = i;
    } else if rm == 4 {
        let sib = r.take(1)? as u8;
        r.encoding.sib = sib;
        r.encoding.sib_scale = 1 << (sib >> 6);
        let b = sib & 7;
        let i = (sib >> 3) & 7;
        mem.scale = 1 << (sib >> 6);
        if b == 5 && m == 0 {
            displacement = 4
        } else {
            mem.base = gpr(e.addr_bits, b + e.base_ext, e.rex)
        }
        if let Some(p) = vsib {
            mem.index = reg(
                p[1],
                i + e.index_ext + if e.evex { e.vvvv & 16 } else { 0 },
                e,
            );
        } else if i != 4 || e.index_ext != 0 {
            mem.index = gpr(e.addr_bits, i + e.index_ext, e.rex)
        } else if mem.scale != 1
            || (mem.base.is_none() && mode != Mode::X64)
            || mem.base.is_some() && b != 4
        {
            mem.index = (e.addr_bits == 64).then_some(R::RIZ);
        }
        r.encoding.sib_base = mem.base;
        r.encoding.sib_index = mem.index.filter(|&r| r != R::RIZ && r != R::EIZ);
    } else if rm == 5 && m == 0 {
        displacement = 4;
        if mode == Mode::X64 {
            mem.base = Some(if e.addr_bits == 32 { R::EIP } else { R::RIP });
        }
    } else {
        mem.base = gpr(e.addr_bits, rm + e.base_ext, e.rex);
    }
    if displacement > 0 {
        r.encoding.disp_offset = r.pos as u8;
        r.encoding.disp_size =
            if e.stable && mode == Mode::X64 && displacement == 4 && e.op_bits == 16 {
                2
            } else {
                displacement as u8
            };
        let value = signed(r.take(displacement)?, displacement);
        mem.displacement = if displacement == 1 {
            value
                * if e.stable && e.uid == 7878 {
                    16
                } else {
                    rm_spec.map_or(1, |p| scale(p[0]))
                }
        } else {
            value
        };
    }
    r.encoding.displacement = mem.displacement;
    Ok(mem)
}
pub(super) fn slots(
    r: &mut Reader,
    e: &Encoding,
    mode: Mode,
    rec: &Record,
) -> Result<Vec<Value>, DecodeError> {
    let recipe = rec.recipe.as_chunks::<2>().0;
    let needs_modrm = recipe
        .iter()
        .any(|p| is_rm(p[0]) || matches!(p[0], enc::REG | enc::FP));
    let mut mrm = 0;
    let mut mem = None;
    if e.has_modrm
        || needs_modrm
        || !e.stable
            && matches!(
                rec.id,
                super::InstructionId::UD0 | super::InstructionId::UD1
            )
    {
        r.encoding.modrm_offset = r.pos as u8;
        mrm = r.take(1)? as u8;
        r.encoding.modrm = mrm;
        if e.map == 1 && !e.vector && (0x20..=0x23).contains(&e.opcode) {
            mrm |= 0xc0
        }
        if mrm >> 6 != 3 {
            mem = Some(memory(
                r,
                e,
                mode,
                mrm,
                recipe.iter().find(|p| is_rm(p[0])),
            )?)
        }
    }
    if e.map == 7 {
        r.take(1)?;
    }
    let mut by_spec = [None; 6];
    let mut spans = [1usize; 6];
    let mut low_nibble = None;
    let mut vvvv = e.vvvv;
    for (i, p) in recipe.iter().enumerate() {
        let (k, t) = (p[0], p[1]);
        let reg_value = |k, n| reg(k, n, e).map(Value::Register).ok_or_else(|| r.invalid());
        let value = match k {
            enc::NONE | enc::DUP => continue,
            enc::WRITEMASK => reg_value(ty::VK, e.mask)?,
            enc::VVVV => {
                vvvv = 0;
                reg_value(
                    t,
                    if mode == Mode::X64 {
                        e.vvvv
                    } else {
                        e.vvvv & 7
                    },
                )?
            }
            enc::REG => reg_value(t, ((mrm >> 3) & 7) + e.reg_ext)?,
            enc::FP => reg_value(ty::ST, mrm & 7)?,
            enc::RB | enc::RO | enc::Rv => reg_value(t, (e.opcode & 7) + e.base_ext)?,
            enc::IRC => Value::Immediate(i64::from(e.rounding)),
            enc::DI | enc::SI => {
                let dst = k == enc::DI;
                spans[i] = if dst { 1 } else { 2 };
                Value::Memory(Memory {
                    base: gpr(e.addr_bits, if dst { 7 } else { 6 }, 0),
                    segment: if dst {
                        (mode != Mode::X64).then_some(R::ES)
                    } else {
                        e.segment
                    },
                    ..Memory::default()
                })
            }
            k if is_rm(k) => {
                if (enc::VSIB..=enc::VSIB_CD8).contains(&k) {
                    vvvv &= 15;
                }
                if let Some(mem) = mem {
                    if !matches!(t, ty::M | ty::MVSIBX | ty::MVSIBY | ty::MVSIBZ) {
                        return Err(r.invalid());
                    }
                    spans[i] = 5;
                    Value::Memory(mem)
                } else {
                    reg_value(t, (mrm & 7) + e.rm_ext)?
                }
            }
            _ => {
                let bytes = match k {
                    enc::IB => 1,
                    enc::IW => 2,
                    enc::ID => 4,
                    enc::IO => 8,
                    enc::Iv
                        if mode == Mode::X64
                            && (e.map == 0 && matches!(e.opcode, 0xe8 | 0xe9)
                                || e.map == 1 && (0x82..=0x8f).contains(&e.opcode)) =>
                    {
                        4
                    }
                    enc::Iv => usize::from(e.op_bits.min(32) / 8),
                    enc::Ia => usize::from(e.addr_bits / 8),
                    _ => return Err(r.invalid()),
                };
                let mut v = if let (enc::IB, Some(n)) = (k, low_nibble.take()) {
                    n
                } else {
                    if k == enc::Ia {
                        r.encoding.disp_offset = r.pos as u8;
                        r.encoding.disp_size = bytes as u8;
                    } else {
                        r.encoding.imm_offset = r.pos as u8;
                        r.encoding.imm_size = bytes as u8;
                    }
                    r.take(bytes)?
                };
                if matches!(t, ty::XMM | ty::YMM | ty::ZMM) {
                    low_nibble = Some(v & 15);
                    reg(t, (v >> 4) as u8, e)
                        .map(Value::Register)
                        .ok_or_else(|| r.invalid())?
                } else if t == ty::MOFFS {
                    spans[i] = 2;
                    r.encoding.displacement = v;
                    Value::Memory(Memory {
                        segment: e.segment,
                        displacement: v,
                        ..Memory::default()
                    })
                } else {
                    if t == ty::REL && k == enc::Iv && mode != Mode::X64 {
                        // This reference path tests the sign bit of the effective
                        // displacement width, separately from the bytes consumed.
                        let sign_bits = e.addr_bits;
                        let sign = 1i64 << (sign_bits - 1);
                        if v & sign != 0 {
                            v |= -(sign << 1);
                        }
                    } else if t == ty::REL
                        || t == ty::IMM && matches!(k, enc::IB | enc::IW | enc::ID)
                    {
                        v = signed(v, bytes)
                    }
                    Value::Immediate(v)
                }
            }
        };
        by_spec[i] = Some(value);
    }
    if e.vector && vvvv != 0 {
        return Err(r.invalid());
    }
    let mut slots = Vec::with_capacity(12);
    for (i, p) in recipe.iter().enumerate() {
        if p[0] == enc::NONE {
            break;
        }
        let n = if p[0] == enc::DUP {
            usize::from(p[1] - ty::DUP1 + 1)
        } else {
            i
        };
        let slot = by_spec[n].ok_or_else(|| r.invalid())?;
        slots.extend(std::iter::repeat_n(slot, spans[n]));
    }
    Ok(slots)
}
