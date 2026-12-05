//! SPARC public records use the pinned IDs and printer-selected operand order.
use crate::{
    bindings::{cs_sparc_op__bindgen_ty_1 as Value, sparc_op_mem},
    translate::Record,
};
use opstone::{
    sparc::{Mode, Operand, Sparc},
    Backend,
};

pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32) -> Option<Record> {
    let isa = if mode & 16 != 0 { Mode::V9 } else { Mode::V8 };
    let i = Sparc::new(isa).decode_one(bytes, pc).ok()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let mut r = Record::new(i.id.0.into(), i.size.into(), i.mnemonic(), args);
    for g in i.groups() {
        r.group(g.0);
    }
    for (slot, rr) in r.detail.regs_read.iter_mut().zip(i.implicit_reads()) {
        *slot = rr.0.into();
        r.detail.regs_read_count += 1;
    }
    for (slot, rr) in r.detail.regs_write.iter_mut().zip(i.implicit_writes()) {
        *slot = rr.0.into();
        r.detail.regs_write_count += 1;
    }
    let d = unsafe { &mut r.detail.__bindgen_anon_1.sparc };
    d.cc = i.cc.0.into();
    d.hint = i.hint.0.into();
    d.op_count = i.operands.len() as u8;
    for (op, dst) in i.operands.into_iter().zip(&mut d.operands) {
        (dst.type_, dst.__bindgen_anon_1) = match op {
            Operand::Register(rr) => (1, Value { reg: rr.0.into() }),
            Operand::Immediate(imm) => (2, Value { imm }),
            Operand::Memory {
                base,
                index,
                displacement,
            } => (
                3,
                Value {
                    mem: sparc_op_mem {
                        base: base.0,
                        index: index.map_or(0, |r| r.0),
                        disp: displacement,
                    },
                },
            ),
        }
    }
    Some(r)
}
