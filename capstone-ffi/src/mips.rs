//! MIPS public records use the pinned IDs and printer-selected operand order.
use crate::{
    bindings::{cs_mips_op__bindgen_ty_1 as Value, mips_op_mem},
    translate::Record,
};
use opstone::{
    mips::{Mips, Mode, Operand},
    Backend, Endian,
};

pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32, endian: Endian) -> Option<Record> {
    let isa = Mode::from_bits(mode & 0x7fff_ffff)?;
    let i = Mips::new(isa, endian).decode_one(bytes, pc).ok()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let mut r = Record::new(i.id.0.into(), i.size.into(), i.mnemonic(), args);
    for g in i.groups() {
        r.group(g.0);
    }
    for (slot, rr) in r.detail.regs_read.iter_mut().zip(i.implicit_reads()) {
        *slot = rr.0;
        r.detail.regs_read_count += 1;
    }
    for (slot, rr) in r.detail.regs_write.iter_mut().zip(i.implicit_writes()) {
        *slot = rr.0;
        r.detail.regs_write_count += 1;
    }
    let d = unsafe { &mut r.detail.__bindgen_anon_1.mips };
    d.op_count = i.operands.len() as u8;
    for (op, dst) in i.operands.into_iter().zip(&mut d.operands) {
        (dst.type_, dst.__bindgen_anon_1) = match op {
            Operand::Register(rr) => (1, Value { reg: rr.0.into() }),
            Operand::Immediate(imm) => (2, Value { imm }),
            Operand::Memory { base, displacement } => (
                3,
                Value {
                    mem: mips_op_mem {
                        base: base.0.into(),
                        disp: displacement,
                    },
                },
            ),
        }
    }
    Some(r)
}
