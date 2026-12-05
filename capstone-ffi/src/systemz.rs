//! Translate SystemZ registers and memory length fields to the 5.0.9 public union.
use crate::{bindings::*, translate::Record};
use opstone::{
    systemz::{Length, Operand, SystemZ},
    Backend,
};

pub(super) fn decode(bytes: &[u8], pc: u64) -> Option<Record> {
    let i = SystemZ.decode_one(bytes, pc).ok()?;
    let mut mnemonic = String::new();
    let mut args = String::new();
    i.write_mnemonic(&mut mnemonic).ok()?;
    i.write_operands(&mut args).ok()?;
    let mut record = Record::new(u32::from(i.id.0), usize::from(i.size), &mnemonic, args);
    for g in i.groups {
        record.group(g.0);
    }
    let regs =
        |rs: &[opstone::systemz::Register]| rs.iter().map(|r| u16::from(r.0)).collect::<Vec<_>>();
    record.implicit(&regs(i.registers_read), &regs(i.registers_written));
    use cs_sysz_op__bindgen_ty_1 as Value;
    let mut detail = cs_sysz {
        cc: u32::from(i.cc),
        op_count: i.operands.len() as u8,
        operands: [cs_sysz_op {
            type_: 0,
            __bindgen_anon_1: Value { imm: 0 },
        }; 6],
    };
    for (slot, op) in detail.operands.iter_mut().zip(i.operands) {
        let (kind, value) = match op {
            Operand::Register(r) => (
                1,
                Value {
                    reg: u32::from(r.0),
                },
            ),
            Operand::Immediate(n) => (2, Value { imm: n }),
            Operand::Memory(m) => (
                3,
                Value {
                    mem: sysz_op_mem {
                        base: m.base.map_or(0, |r| r.0),
                        index: m.index.map_or(0, |r| r.0),
                        disp: m.displacement,
                        length: match m.length {
                            Some(Length::Constant(n)) => n,
                            Some(Length::Register(r)) => u64::from(r.0),
                            None => 0,
                        },
                    },
                },
            ),
        };
        *slot = cs_sysz_op {
            type_: kind,
            __bindgen_anon_1: value,
        };
    }
    record.detail.__bindgen_anon_1.sysz = detail;
    Some(record)
}
