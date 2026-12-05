//! Stable C union lowering for the Motorola 68000 family.
use crate::{bindings::*, translate::Record};
use opstone::{
    m68k::{Cpu, M68k, Value},
    Backend,
};
pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32) -> Option<Record> {
    let i = M68k(Cpu::from_mode(mode)).decode_one(bytes, pc).ok()?;
    let (mut mnemonic, mut args) = (String::new(), String::new());
    i.write_mnemonic(&mut mnemonic).ok()?;
    i.write_operands(&mut args).ok()?;
    let mut r = Record::new(i.id.0.into(), i.size.into(), &mnemonic, args);
    let regs = |v: &[opstone::m68k::Register]| v.iter().map(|r| r.0).collect::<Vec<_>>();
    r.implicit(&regs(&i.registers_read), &regs(&i.registers_written));
    for &g in &i.groups {
        r.group(g);
    }
    // The release initializes unused operand slots as register operands.
    let mut out = cs_m68k {
        operands: [cs_m68k_op {
            __bindgen_anon_1: cs_m68k_op__bindgen_ty_1 { imm: 0 },
            mem: m68k_op_mem {
                base_reg: 0,
                index_reg: 0,
                in_base_reg: 0,
                in_disp: 0,
                out_disp: 0,
                disp: 0,
                scale: 0,
                bitfield: 0,
                width: 0,
                offset: 0,
                index_size: 0,
            },
            br_disp: m68k_op_br_disp {
                disp: 0,
                disp_size: 0,
            },
            register_bits: 0,
            type_: 1,
            address_mode: 0,
        }; 4],
        op_size: m68k_op_size {
            type_: i.size_kind.into(),
            __bindgen_anon_1: m68k_op_size__bindgen_ty_1 {
                cpu_size: i.operand_width.into(),
            },
        },
        op_count: i.operands.len() as u8,
    };
    for (s, op) in out.operands.iter_mut().zip(i.operands) {
        let (d, w) = if let Value::Branch {
            displacement,
            width,
        } = op.value
        {
            (displacement, width)
        } else {
            (0, 0)
        };
        let ty = match op.value {
            Value::Invalid => 0,
            Value::Register(_) => 1,
            Value::Immediate(_) => 2,
            Value::Memory => 3,
            Value::Float32(_) => 4,
            Value::Float64(_) => 5,
            Value::RegisterMask(_) => 6,
            Value::RegisterPair(_, _) => 7,
            Value::Branch { .. } => 8,
        };
        let m = op.memory;
        s.type_ = ty;
        s.address_mode = op.address_mode.into();
        s.__bindgen_anon_1 = cs_m68k_op__bindgen_ty_1 {
            imm: op.encoded_value,
        };
        s.br_disp = m68k_op_br_disp {
            disp: d,
            disp_size: w,
        };
        s.register_bits = op.register_mask;
        s.mem = m68k_op_mem {
            base_reg: m.base.0.into(),
            index_reg: m.index.0.into(),
            in_base_reg: 0,
            in_disp: m.inner_displacement,
            out_disp: m.outer_displacement,
            disp: m.displacement,
            scale: m.scale,
            bitfield: m.bitfield.into(),
            width: m.width,
            offset: m.offset,
            index_size: m.index_long.into(),
        };
    }
    r.detail.__bindgen_anon_1.m68k = out;
    Some(r)
}
