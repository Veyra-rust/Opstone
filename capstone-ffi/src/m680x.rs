//! Marshal the CPU-specific native operands to the Capstone 5.0.9 C records.
use crate::{bindings::*, translate::Record};
use opstone::{
    m680x::{Cpu, M680x, OperandValue as V},
    Backend,
};

pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32, unsigned: bool) -> Option<Record> {
    let i = M680x::new(Cpu::from_mode(mode)?)
        .decode_one(bytes, pc)
        .ok()?;
    let mut args = String::new();
    i.write_operands(&mut args, unsigned).ok()?;
    let mut r = Record::new(u32::from(i.id.0), usize::from(i.size), i.mnemonic(), args);
    for &g in &i.groups {
        r.group(g)
    }
    let registers =
        |rs: &[opstone::m680x::Register]| rs.iter().map(|r| u16::from(r.0)).collect::<Vec<_>>();
    r.implicit(
        &registers(&i.registers_read),
        &registers(&i.registers_written),
    );
    // Record::new zeroes the architecture union. Initialize the active M680X arm.
    let detail = unsafe { &mut r.detail.__bindgen_anon_1.m680x };
    detail.flags = (1 << i.mnemonic_operands) - 1;
    detail.op_count = i.operands.len() as u8;
    for (s, op) in detail.operands.iter_mut().zip(i.operands) {
        use cs_m680x_op__bindgen_ty_1 as U;
        let (kind, v) = match op.value {
            V::Register(reg) => (
                1,
                U {
                    reg: u32::from(reg.0),
                },
            ),
            V::Immediate(imm) => (2, U { imm }),
            V::Indexed(x) => (
                3,
                U {
                    idx: m680x_op_idx {
                        base_reg: x.base.0.into(),
                        offset_reg: x.offset_register.0.into(),
                        offset: x.offset,
                        offset_addr: x.offset_address,
                        offset_bits: x.offset_bits,
                        inc_dec: x.increment,
                        flags: u8::from(x.indirect)
                            | (u8::from(x.omit_comma) << 1)
                            | (u8::from(x.post_increment) << 2),
                    },
                },
            ),
            V::Extended { address, indirect } => (
                4,
                U {
                    ext: m680x_op_ext { address, indirect },
                },
            ),
            V::Direct(direct_addr) => (5, U { direct_addr }),
            V::Relative { address, offset } => (
                6,
                U {
                    rel: m680x_op_rel { address, offset },
                },
            ),
            V::Constant(const_val) => (7, U { const_val }),
        };
        s.type_ = kind;
        s.__bindgen_anon_1 = v;
        s.size = op.size;
        s.access = op.access.0;
    }
    Some(r)
}
