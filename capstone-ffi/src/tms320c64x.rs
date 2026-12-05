//! Translate C64x native records into Capstone 5.0.9 public records.
use crate::bindings::*;
use crate::translate::Record;
use opstone::{
    tms320c64x::{Displacement, Modification, Operand, Tms320C64x},
    Backend, Endian,
};

pub(super) fn decode(bytes: &[u8], pc: u64, endian: Endian, detail: bool) -> Option<Record> {
    let i = Tms320C64x { endian, detail }.decode_one(bytes, pc).ok()?;
    let mut mnemonic = String::new();
    let mut args = String::new();
    i.write_mnemonic(&mut mnemonic).ok()?;
    i.write_operands(&mut args).ok()?;
    let mut record = Record::new(u32::from(i.id.0), 4, &mnemonic, args);
    for &g in i.groups {
        record.group(g);
    }
    let regs = |rs: &[opstone::tms320c64x::Register]| {
        rs.iter().map(|r| u16::from(r.0)).collect::<Vec<_>>()
    };
    record.implicit(&regs(i.registers_read), &regs(i.registers_written));
    let mut out = cs_tms320c64x {
        op_count: i.operands.len() as u8,
        operands: [cs_tms320c64x_op {
            type_: 0,
            __bindgen_anon_1: cs_tms320c64x_op__bindgen_ty_1 { imm: 0 },
        }; 8],
        funit: cs_tms320c64x__bindgen_ty_2 {
            unit: u32::from(i.unit.unit),
            side: u32::from(i.unit.side),
            crosspath: u32::from(i.unit.crosspath),
        },
        condition: cs_tms320c64x__bindgen_ty_1 {
            reg: i.condition.map_or(0, |r| u32::from(r.0)),
            zero: u32::from(i.condition_zero),
        },
        parallel: u32::from(i.parallel),
    };
    use cs_tms320c64x_op__bindgen_ty_1 as Value;
    for (slot, op) in out.operands.iter_mut().zip(i.operands) {
        let (kind, v) = match op {
            Operand::Register(r) => (
                1,
                Value {
                    reg: u32::from(r.0),
                },
            ),
            Operand::Immediate(n) => (2, Value { imm: n as i32 }),
            Operand::RegisterPair(r) => (
                64,
                Value {
                    reg: u32::from(r.0),
                },
            ),
            Operand::Memory(m) => {
                let (disptype, disp) = match m.displacement {
                    Displacement::Constant(n) => (1, u32::from(n)),
                    Displacement::Register(r) => (2, u32::from(r.0)),
                };
                (
                    3,
                    Value {
                        mem: tms320c64x_op_mem {
                            base: u32::from(m.base.0),
                            disp,
                            disptype,
                            unit: u32::from(m.unit),
                            scaled: u32::from(m.scaled),
                            direction: if m.forward { 1 } else { 2 },
                            modify: match m.modification {
                                Modification::None => 1,
                                Modification::Pre => 2,
                                Modification::Post => 3,
                            },
                        },
                    },
                )
            }
        };
        *slot = cs_tms320c64x_op {
            type_: kind,
            __bindgen_anon_1: v,
        };
    }
    record.detail.__bindgen_anon_1.tms320c64x = out;
    Some(record)
}
