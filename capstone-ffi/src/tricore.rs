//! Translate native TriCore detail into the stable C union.
use crate::{bindings::*, translate::Record};
use opstone::{
    tricore::{OperandValue, Profile, TriCore},
    Backend,
};
pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32) -> Option<Record> {
    let i = TriCore(Profile::from_mode(mode))
        .decode_one(bytes, pc)
        .ok()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let mut out = Record::new(i.id.0.into(), i.size.into(), i.mnemonic(), args);
    out.implicit(&i.registers_read, &i.registers_written);
    for &g in i.groups {
        out.group(g);
    }
    let mut detail = cs_tricore {
        op_count: i.operands.len() as u8,
        operands: [cs_tricore_op {
            type_: 0,
            __bindgen_anon_1: cs_tricore_op__bindgen_ty_1 { imm: 0 },
            access: 0,
        }; 8],
        update_flags: i.updates_flags,
    };
    use cs_tricore_op__bindgen_ty_1 as V;
    for (slot, op) in detail.operands.iter_mut().zip(i.operands) {
        let (ty, val) = match op.value {
            OperandValue::Register(r) => (
                1,
                V {
                    reg: u32::from(r.0),
                },
            ),
            OperandValue::Immediate(n) => (2, V { imm: n }),
            OperandValue::Memory { base, displacement } => (
                3,
                V {
                    mem: tricore_op_mem {
                        base: base.0,
                        disp: displacement,
                    },
                },
            ),
        };
        *slot = cs_tricore_op {
            type_: ty,
            __bindgen_anon_1: val,
            access: op.access,
        };
    }
    out.detail.__bindgen_anon_1.tricore = detail;
    Some(out)
}
