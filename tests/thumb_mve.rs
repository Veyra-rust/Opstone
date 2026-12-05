//! Public-record regression cases for Armv8.1-M low-overhead loops and MVE.
use opstone::arm::{
    Arm, InstructionId as Id, Mode, OperandValue, Register as R, Shift, ShiftAmount, ShiftKind,
    VectorPredicate::{Else, Then},
};
use opstone::{Access, Backend, DecodeError, Endian, Flow, StreamState};

fn thumb(endian: Endian) -> Arm {
    Arm::new(Mode::Thumb, endian)
        .with_mclass(true)
        .with_v8(true)
}

#[test]
fn loop_targets_use_thumb_pc_and_wrap_at_32_bits() {
    let cpu = thumb(Endian::Big);
    let dls = cpu.decode_one(&[0xf0, 0x42, 0xe0, 0x01], 0x1002).unwrap();
    assert_eq!(dls.to_string(), "dls lr, r2");
    assert_eq!(dls.registers_read, [R::R2]);
    assert_eq!(dls.registers_written, [R::LR]);
    assert_eq!((dls.flow, dls.target), (Flow::Next, None));
    let wls = cpu
        .decode_one(&[0xf0, 0x00, 0xc3, 0x43], 0xffff_fff0)
        .unwrap();
    assert_eq!(wls.id, Id::WLSTP);
    assert_eq!(wls.target, Some(0x678));
    assert_eq!(wls.target_mode, Some(Mode::Thumb));
    assert_eq!(
        wls.operands.last().unwrap().value,
        OperandValue::Immediate(0x678)
    );
    let end = cpu.decode_one(&[0xf0, 0x1f, 0xcf, 0xff], 0).unwrap();
    assert_eq!(end.id, Id::LETP);
    assert_eq!(
        (end.flow, end.target),
        (Flow::Conditional, Some(0xffff_f006))
    );
    assert_eq!(end.registers_read, [R::LR]);
    // VCTP shares the loop table's LCTP encoding space, including a PC
    // count register that the pinned MVE operand decoder accepts as soft-fail.
    let tail = cpu.decode_one(&[0xf0, 0x0f, 0xe8, 0x01], 0x1002).unwrap();
    assert_eq!(tail.id, Id::VCTP);
    assert_eq!(tail.registers_read, [R::PC]);
    let clear = cpu.decode_one(&[0xf0, 0x0f, 0xe0, 0x01], 0x1002).unwrap();
    assert_eq!((clear.id, clear.operands.len()), (Id::LCTP, 0));
    assert!(matches!(
        cpu.decode_one(&[0xf7, 0xff, 0xef, 0xfe], 0x1002),
        Err(DecodeError::Invalid { .. })
    ));
    assert_eq!(
        Arm::new(Mode::Thumb, Endian::Big)
            .decode_one(&[0xf7, 0xff, 0xef, 0xfe], 0x1002)
            .unwrap()
            .id,
        Id::BLX
    );
}

#[test]
fn gather_scatter_and_interleave_expose_memory_and_vector_registers() {
    let cpu = thumb(Endian::Little);
    let load = cpu.decode_one(&[0x90, 0xfc, 0x43, 0x0f], 0x2000).unwrap();
    assert_eq!(load.to_string(), "vldrw.u32 q0, [r0, q1, uxtw #2]");
    assert!(
        matches!(load.operands[1].value,OperandValue::Memory(m) if m.base == R::R0 && m.index == Some(R::Q1) && m.shift==Some(Shift {kind:ShiftKind::Uxtw,amount:ShiftAmount::Immediate(2)}))
    );
    assert_eq!(load.operands[1].access, Access::READ);
    assert!(load.registers_read.contains(&R::Q1));
    assert_eq!(load.registers_written, [R::Q0]);
    let store = cpu.decode_one(&[0x22, 0xfd, 0x01, 0xff], 0x2004).unwrap();
    assert_eq!(store.to_string(), "vstrd.64 q7, [q1, #-8]!");
    assert!(store.writeback && store.registers_written.contains(&R::Q1));
    assert!(
        matches!(store.operands[1].value,OperandValue::Memory(m) if m.base==R::Q1 && !m.post_index && m.displacement == -8)
    );
    let post = cpu.decode_one(&[0x34, 0xec, 0x19, 0xbe], 0x2008).unwrap();
    assert!(
        matches!(post.operands[1].value,OperandValue::Memory(m) if m.post_index && m.displacement== -25)
    );
    let list = cpu.decode_one(&[0xb0, 0xfc, 0x01, 0x7f], 0x200c).unwrap();
    assert_eq!(list.to_string(), "vld40.32 {q3, q4, q5, q6}, [r0]!");
    assert!(matches!(
        list.operands[0].value,
        OperandValue::VectorList {
            first: R::Q3,
            count: 4,
            stride: 1,
            ..
        }
    ));
    assert_eq!(list.operands[0].access, Access::READ_WRITE);
    for reg in [R::Q3, R::Q4, R::Q5, R::Q6, R::R0] {
        assert!(list.registers_read.contains(&reg) && list.registers_written.contains(&reg));
    }
    assert!(matches!(
        cpu.decode_one(&[0xb0, 0xfc, 0x01, 0xbf], 0x2010),
        Err(DecodeError::Invalid { .. })
    ));
}

#[test]
fn predicate_status_memory_has_scalar_addressing() {
    let cpu = thumb(Endian::Little);
    let store = cpu.decode_one(&[0x6d, 0xec, 0x86, 0xaf], 0x1002).unwrap();
    assert_eq!(store.to_string(), "vstr p0, [sp], #-0x18");
    assert_eq!(store.operands[0].value, OperandValue::Register(R::P0));
    assert!(store.registers_read.contains(&R::P0));
    assert_eq!(store.registers_written, [R::SP]);
    assert!(
        matches!(store.operands[1].value,OperandValue::Memory(m) if m.base==R::SP && m.post_index && m.displacement== -24)
    );
    let load = cpu.decode_one(&[0xf6, 0xed, 0x80, 0x8f], 0x1006).unwrap();
    assert_eq!(load.to_string(), "vldr vpr, [r6, #0]!");
    assert!(load.registers_written.contains(&R::VPR));
    assert!(load.registers_written.contains(&R::R6));
}

#[test]
fn vpt_advances_on_success_and_uses_halfword_endian_order() {
    let cpu = thumb(Endian::Big);
    let mut state = StreamState::default();
    let prefix = cpu
        .decode_next(&[0xfe, 0x41, 0x2f, 0x02], 0x1002, &mut state)
        .unwrap();
    assert_eq!(prefix.to_string(), "vpteee.i8 eq, q0, q1");
    assert_eq!(prefix.condition, Some(0));
    assert_eq!(prefix.predicate_mask, Some(15));
    assert_eq!(prefix.registers_written, [R::VPR]);
    let saved = state;
    let short = cpu.decode_next(&[0xed, 0x90, 0x1e], 0x1006, &mut state);
    assert!(matches!(
        short,
        Err(DecodeError::Truncated {
            needed: 4,
            available: 3,
            ..
        })
    ));
    assert_eq!(state, saved);
    assert!(matches!(
        cpu.decode_next(&[0xfc, 0xb0, 0xbf, 0x01], 0x1006, &mut state),
        Err(DecodeError::Invalid { .. })
    ));
    assert_eq!(state, saved);
    let load = [0xed, 0x90, 0x1e, 0];
    for (slot, pred) in [Some(Then), Some(Else), Some(Else), Some(Else), None]
        .into_iter()
        .enumerate()
    {
        let insn = cpu
            .decode_next(&load, 0x1006 + 4 * slot as u64, &mut state)
            .unwrap();
        assert_eq!(insn.vector_predicate, pred);
        assert_eq!(insn.condition, None);
        assert_eq!(insn.id, Id::VLDRB);
        assert_eq!(
            insn.mnemonic(),
            match pred {
                Some(Then) => "vldrbt.u8",
                Some(Else) => "vldrbe.u8",
                None => "vldrb.u8",
            }
        );
    }
    assert_eq!(state, StreamState::default());
    let mut independent = saved;
    let first = cpu.decode_next(&load, 0x7000, &mut independent).unwrap();
    assert!(first.vector_predicate.is_none());
    assert_eq!(independent, StreamState::default());
    let raw = cpu.decode_one(&[0xfe, 0x41, 0x2f, 0x01], 0).unwrap();
    assert_eq!(raw.to_string(), "vpteee.u8 cs, q0, q0");
    assert!(!raw.registers_read.contains(&R::CPSR));
}

#[test]
fn vector_and_scalar_predicate_fields_follow_the_decoded_family() {
    let cpu = thumb(Endian::Little);
    let raw = [
        0x41, 0xfe, 0x02, 0x2f, // vpteee.i8
        0x30, 0xee, 0x81, 0x0a, // scalar VFP consumes the first slot as NE
        0x30, 0xee, 0x81, 0x0a, // and the second as HS
        0x08, 0xbf, // IT takes one vector slot
        0x90, 0xed, 0x00, 0x1e, // MVE in IT has no scalar predicate
        0x90, 0xed, 0x00, 0x1e, // last vector slot
    ];
    let seq = cpu
        .instructions(&raw, 0x1002)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(seq[1].mnemonic(), "vaddne.f32");
    assert_eq!(seq[1].vector_predicate, None);
    assert_eq!(seq[2].condition, Some(2));
    assert_eq!(seq[3].predicate_mask, Some(1));
    assert_eq!(seq[4].condition, None);
    assert_eq!(seq[4].vector_predicate, None);
    assert_eq!(seq[5].vector_predicate, Some(Else));
}

#[test]
fn contiguous_soft_failure_can_preserve_a_predicate_slot() {
    let cpu = thumb(Endian::Little);
    let mut s = StreamState::default();
    let prefix = cpu.decode_next(&[0x08, 0xbf], 0xfffe, &mut s).unwrap();
    assert_eq!(prefix.to_string(), "it eq");
    let saved = s;
    s.advance_soft_failed(0x9000, 2);
    assert_eq!(s, saved);
    s.advance_soft_failed(0x10000, 2);
    let next = cpu.decode_next(&[1, 0x20], 0x10002, &mut s).unwrap();
    assert_eq!(next.condition, Some(0));
    assert_eq!(s, StreamState::default());
}
