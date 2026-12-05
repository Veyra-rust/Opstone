//! Marshal native SuperH records, including all parallel DSP slots.
use crate::{bindings::*, translate::Record};
use opstone::{
    sh::{Operand, SuperH},
    Backend,
};
pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32) -> Option<Record> {
    let i = SuperH::from_mode(mode)?.decode_one(bytes, pc).ok()?;
    let (mnemonic, args) = i.text();
    let mut rec = Record::new(i.id.0.into(), i.size.into(), &mnemonic, args);
    for &g in &i.groups {
        rec.group(g);
    }
    rec.implicit(
        &i.registers_read.iter().map(|r| r.0).collect::<Vec<_>>(),
        &i.registers_written.iter().map(|r| r.0).collect::<Vec<_>>(),
    );
    // The record starts zeroed. The SH detail.insn member remains zero in 5.0.9.
    let detail = unsafe { &mut rec.detail.__bindgen_anon_1.sh };
    detail.size = i.data_width;
    detail.op_count = i.operands.len() as u8;
    for (slot, op) in detail.operands.iter_mut().zip(i.operands) {
        use cs_sh_op__bindgen_ty_1 as Value;
        let (kind, v) = match op {
            Operand::Register(r) => (1, Value { reg: r.0.into() }),
            Operand::Immediate(imm) => (2, Value { imm }),
            Operand::Memory(m) => (
                3,
                Value {
                    mem: sh_op_mem {
                        address: m.mode as u32,
                        reg: m.register.0.into(),
                        disp: m.displacement,
                    },
                },
            ),
            Operand::Dsp(d) => (
                0,
                Value {
                    dsp: sh_op_dsp {
                        insn: d.opcode.0.into(),
                        operand: d.kinds.map(|k| k as u32),
                        r: d.registers.map(|r| r.0.into()),
                        cc: d.condition as u32,
                        imm: d.immediate,
                        size: d.width.into(),
                    },
                },
            ),
        };
        slot.type_ = kind;
        slot.__bindgen_anon_1 = v;
    }
    Some(rec)
}
