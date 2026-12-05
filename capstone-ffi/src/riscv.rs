//! RISC-V public records use the pinned IDs and printer-selected operand order.
use crate::{
    bindings::{cs_riscv_op__bindgen_ty_1 as Value, riscv_op_mem},
    translate::Record,
};
use opstone::{
    riscv::{Mode, Operand, RiscV},
    Backend,
};

pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32) -> Option<Record> {
    let isa = if mode & 2 == 0 {
        Mode::Rv32
    } else {
        Mode::Rv64
    };
    let i = RiscV::new(isa, mode & 4 != 0).decode_one(bytes, pc).ok()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let mut r = Record::new(i.id.0.into(), i.size.into(), i.mnemonic(), args);
    for g in i.groups() {
        r.group(g.0);
    }
    for rr in i.implicit_reads() {
        r.implicit(&[rr.0.into()], &[]);
    }
    for rr in i.implicit_writes() {
        r.implicit(&[], &[rr.0.into()]);
    }
    let d = unsafe { &mut r.detail.__bindgen_anon_1.riscv };
    d.need_effective_addr = i.need_effective_addr;
    d.op_count = i.operands.len() as u8;
    for (op, dst) in i.operands.into_iter().zip(&mut d.operands) {
        (dst.type_, dst.__bindgen_anon_1) = match op {
            Operand::Register(rr) => (1, Value { reg: rr.0.into() }),
            Operand::Immediate(imm) => (2, Value { imm }),
            Operand::Memory { base, displacement } => (
                3,
                Value {
                    mem: riscv_op_mem {
                        base: base.0.into(),
                        disp: displacement,
                    },
                },
            ),
        }
    }
    Some(r)
}
