//! Lower native XCore records to the stable public union.
use crate::bindings::{cs_xcore, cs_xcore_op, cs_xcore_op__bindgen_ty_1 as Value, xcore_op_mem};
use crate::translate::Record;
use opstone::{
    xcore::{Operand, XCore},
    Backend,
};

pub(super) fn decode(bytes: &[u8], pc: u64) -> Option<Record> {
    let i = XCore.decode_one(bytes, pc).ok()?;
    let mut text = String::new();
    i.write_operands(&mut text).ok()?;
    let mut record = Record::new(u32::from(i.id.0), usize::from(i.size), i.mnemonic(), text);
    if i.is_jump {
        record.group(1)
    }
    let regs =
        |s: &[opstone::xcore::Register]| s.iter().map(|r| u16::from(r.0)).collect::<Vec<_>>();
    record.implicit(&regs(i.registers_read), &regs(i.registers_written));
    let mut detail = cs_xcore {
        op_count: i.operands.len() as u8,
        operands: [cs_xcore_op {
            type_: 0,
            __bindgen_anon_1: Value { imm: 0 },
        }; 8],
    };
    for (slot, op) in detail.operands.iter_mut().zip(i.operands) {
        let (kind, value) = match op {
            Operand::Immediate(v) => (2, Value { imm: v }),
            Operand::Register(r) => (
                1,
                Value {
                    reg: u32::from(r.0),
                },
            ),
            Operand::Memory(m) => (
                3,
                Value {
                    mem: xcore_op_mem {
                        base: m.base.0,
                        index: m.index.0,
                        disp: m.displacement,
                        direct: i32::from(m.direction),
                    },
                },
            ),
        };
        *slot = cs_xcore_op {
            type_: kind,
            __bindgen_anon_1: value,
        };
    }
    record.detail.__bindgen_anon_1.xcore = detail;
    Some(record)
}
