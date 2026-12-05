//! Translate BPF records into the released 5.0.9 public layout.
use crate::{bindings::*, translate::Record};
use opstone::{
    bpf::{Bpf, Mode, OperandValue as V},
    Backend, Endian,
};

pub(super) fn decode(bytes: &[u8], pc: u64, mode: u32, endian: Endian) -> Option<Record> {
    let mode = if mode & 1 == 0 {
        Mode::Classic
    } else {
        Mode::Extended
    };
    let i = Bpf::new(mode, endian).decode_one(bytes, pc).ok()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let mut r = Record::new(i.id.0.into(), i.size.into(), i.mnemonic(), args);
    r.group(i.group as u8);
    if let Some(rr) = i.implicit_read() {
        r.implicit(&[rr.0.into()], &[]);
    }
    if let Some(rr) = i.implicit_write() {
        r.implicit(&[], &[rr.0.into()]);
    }
    let b = unsafe { &mut r.detail.__bindgen_anon_1.bpf };
    b.op_count = i.operands.len() as u8;
    for (source, dest) in i.operands.iter().zip(&mut b.operands) {
        dest.access = source.access.0;
        use cs_bpf_op__bindgen_ty_1 as U;
        (dest.type_, dest.__bindgen_anon_1) = match source.value {
            V::Register(rr) => (1, U { reg: rr.0 }),
            V::Immediate(imm) => (2, U { imm }),
            V::Offset(off) => (3, U { off }),
            V::Memory { base, displacement } => (
                4,
                U {
                    mem: bpf_op_mem {
                        base: base.map_or(0, |rr| rr.0.into()),
                        disp: displacement,
                    },
                },
            ),
            V::ScratchMemory(mmem) => (5, U { mmem }),
            V::HeaderLength(msh) => (6, U { msh }),
            V::PacketLength => (7, U { ext: 1 }),
        };
    }
    Some(r)
}
