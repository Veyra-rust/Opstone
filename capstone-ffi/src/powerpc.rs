//! PowerPC public records use the pinned IDs and printer-selected operand order.
use crate::{
    bindings::{cs_ppc_op__bindgen_ty_1 as Value, ppc_op_mem},
    translate::Record,
};
use opstone::{
    powerpc::{Mode, Operand, PowerPc, Syntax},
    Backend, Endian,
};

pub(super) fn decode(
    bytes: &[u8],
    pc: u64,
    mode: u32,
    endian: Endian,
    syntax: usize,
) -> Option<Record> {
    let isa = Mode::from_bits(mode & 0x7fff_ffff)?;
    let i = PowerPc::new(isa, endian).decode_one(bytes, pc).ok()?;
    let mut args = String::new();
    i.write_operands(
        &mut args,
        if syntax == 3 {
            Syntax::Numeric
        } else {
            Syntax::RegisterNames
        },
    )
    .ok()?;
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
    let d = unsafe { &mut r.detail.__bindgen_anon_1.ppc };
    d.bc = i.branch_condition.into();
    d.bh = i.branch_hint.into();
    d.update_cr0 = i.updates_cr0;
    d.op_count = i.operands.len() as u8;
    for (op, dst) in i.operands.into_iter().zip(&mut d.operands) {
        (dst.type_, dst.__bindgen_anon_1) = match op {
            Operand::Register(rr) => (1, Value { reg: rr.0.into() }),
            Operand::Immediate(imm) => (2, Value { imm }),
            Operand::Memory { base, displacement } => (
                3,
                Value {
                    mem: ppc_op_mem {
                        base: base.0.into(),
                        disp: displacement,
                    },
                },
            ),
        }
    }
    Some(r)
}

/// The hand-written aliases return before the 5.0.9 printer updates its mnemonic scratch
/// buffer. In cs_disasm_iter only, its post-printer therefore reads the caller's prior mnemonic.
pub(super) fn post_iter(id: u32, d: &mut crate::bindings::cs_detail, prior: &[std::ffi::c_char]) {
    use opstone::powerpc::InstructionId as Id;
    let id = Id(id as u16);
    let p = unsafe { &mut d.__bindgen_anon_1.ppc };
    if !matches!(
        id,
        Id::SLWI
            | Id::SRWI
            | Id::SLDI
            | Id::MR
            | Id::DCBT
            | Id::DCBTST
            | Id::DCBTSTT
            | Id::DCBFL
            | Id::DCBFLP
    ) && !(id == Id::DCBF && p.op_count == 2)
    {
        return;
    }
    let bytes = &prior[..prior.iter().position(|&b| b == 0).unwrap_or(prior.len())];
    let has = |b: u8| bytes.contains(&(b as std::ffi::c_char));
    p.update_cr0 |= has(b'.');
    p.bh = if has(b'+') {
        1
    } else if has(b'-') {
        2
    } else {
        0
    };
}
