//! Stable MOS65XX C detail. The native backend uses the 5.0.9 numeric IDs.
use crate::bindings::{cs_mos65xx, cs_mos65xx_op, cs_mos65xx_op__bindgen_ty_1 as Value};
use crate::translate::Record;
use opstone::mos65xx::{Cpu, Mos65xx, Operand, Syntax};
use opstone::Backend;

pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32, syntax: usize) -> Option<Record> {
    let cpu = if mode & 0x70 != 0 {
        Cpu::W65816 {
            long_m: mode & 32 != 0,
            long_x: mode & 64 != 0,
        }
    } else if mode & 8 != 0 {
        Cpu::W65c02
    } else if mode & 4 != 0 {
        Cpu::C65c02
    } else {
        Cpu::Mos6502
    };
    let backend = Mos65xx {
        cpu,
        syntax: if syntax == 5 {
            Syntax::Motorola
        } else {
            Syntax::Default
        },
    };
    let i = backend.decode_one(bytes, pc).ok()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let mut record = Record::new(u32::from(i.id.0), usize::from(i.size), i.mnemonic(), args);
    record.implicit(
        &i.registers_read
            .iter()
            .map(|x| *x as u16)
            .collect::<Vec<_>>(),
        &i.registers_written
            .iter()
            .map(|x| *x as u16)
            .collect::<Vec<_>>(),
    );
    for g in i.groups {
        record.group(g as u8);
    }
    let mut detail = cs_mos65xx {
        am: i.address_mode as u32,
        modifies_flags: i.modifies_flags,
        op_count: i.operands.len() as u8,
        operands: [cs_mos65xx_op {
            type_: 0,
            __bindgen_anon_1: Value { mem: 0 },
        }; 3],
    };
    for (op, dest) in i.operands.into_iter().zip(&mut detail.operands) {
        match op {
            Operand::Register(r) => {
                dest.type_ = 1;
                dest.__bindgen_anon_1.reg = r as u32;
            }
            Operand::Immediate(n) => {
                dest.type_ = 2;
                dest.__bindgen_anon_1.imm = n;
            }
            Operand::Memory(n) => {
                dest.type_ = 3;
                dest.__bindgen_anon_1.mem = n;
            }
        }
    }
    record.detail.__bindgen_anon_1.mos65xx = detail;
    Some(record)
}
