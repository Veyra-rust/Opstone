//! Pinned AArch32 public-field regressions for scalar and exception-state transfers.
use opstone::arm::{
    Arm, InstructionId as Id, Mode, OperandValue as V, Register as R, Shift, ShiftAmount, ShiftKind,
};
use opstone::{Access, Backend, Endian, Flow};

#[test]
fn register_shift_aliases_preserve_the_count_and_reference_access() {
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let shift = Some(Shift {
        kind: ShiftKind::Lsl,
        amount: ShiftAmount::Register(R::R2),
    });
    let mov = arm.decode_one(&0xe1a01213u32.to_le_bytes(), 0).unwrap();
    assert_eq!(mov.id, Id::MOV);
    assert_eq!(mov.to_string(), "lsl r1, r3, r2");
    assert_eq!(mov.operands[1].shift, shift);
    assert_eq!(mov.operands[2].value, V::Register(R::R2));
    assert_eq!(mov.registers_read, [R::R3, R::R2]);
    let add = arm.decode_one(&0xe0841213u32.to_le_bytes(), 0).unwrap();
    assert_eq!(add.to_string(), "add r1, r4, r3, lsl r2");
    assert_eq!(add.operands[2].shift, shift);
    assert_eq!(add.registers_read, [R::R4, R::R3]);
    let branch = arm.decode_one(&0xe3a0f12au32.to_le_bytes(), 0).unwrap();
    assert_eq!(branch.to_string(), "mov pc, #0x8000000a");
    assert_eq!(branch.operands[1].value, V::Immediate(-2147483638));
    let status = arm.decode_one(&0xe328f12au32.to_le_bytes(), 0).unwrap();
    assert_eq!(status.to_string(), "msr apsr_nzcvq, #0x8000000a");
    assert_eq!(status.operands[1].value, V::Immediate(-2147483638));
}

#[test]
fn vector_multiply_lane_and_status_destinations() {
    let arm = Arm::new(Mode::Arm, Endian::Little).with_v8(true);
    let mul = arm.decode_one(&0xf2d82868u32.to_le_bytes(), 0).unwrap();
    assert_eq!(mul.to_string(), "vmul.i16 d18, d8, d0[3]");
    assert_eq!(
        mul.operands[2].value,
        V::VectorElement {
            reg: R::D0,
            lane: 3
        }
    );
    let dot = arm.decode_one(&0xfc210d12u32.to_le_bytes(), 0).unwrap();
    assert_eq!(dot.id, Id::VUDOT);
    assert_eq!(dot.operands[0].access, Access(3));
    assert_eq!(dot.registers_written, [R::D0]);
    let read = arm.decode_one(&0xeef5da10u32.to_le_bytes(), 0).unwrap();
    assert_eq!(read.to_string(), "vmrs sp, mvfr2");
    assert_eq!(read.registers_read, [R::FPSCR, R::MVFR2]);
    let write = arm.decode_one(&0xeee20a10u32.to_le_bytes(), 0).unwrap();
    assert_eq!(write.to_string(), "vmsr fpscr_nzcvqc, r0");
    assert_eq!(write.operands.len(), 1);
    assert_eq!(write.implicit_status_destination, Some(R::FPSCR_NZCVQC));
    assert!(!write.updates_flags);
}

#[test]
fn exception_state_operands_and_block_transfer_caret() {
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let thumb = Arm::new(Mode::Thumb, Endian::Big);
    let srs = arm.decode_one(&0xf86d0515u32.to_le_bytes(), 0).unwrap();
    assert_eq!(srs.to_string(), "srsda sp!, #0x15");
    assert_eq!(srs.operands.len(), 1);
    assert_eq!(srs.operands[0].value, V::Immediate(21));
    assert!(!srs.writeback);
    let srs = thumb.decode_one(&0xe82dc01fu32.to_be_bytes(), 0).unwrap();
    assert_eq!(srs.to_string(), "srsdb sp!, #0x1f");
    assert_eq!(srs.operands[0].value, V::Register(R::SP));
    assert_eq!(srs.operands[0].access, Access(3));
    let rfe = thumb.decode_one(&0xe9bec000u32.to_be_bytes(), 0).unwrap();
    assert_eq!(rfe.to_string(), "rfeia lr!");
    assert_eq!(rfe.flow, Flow::Return);
    let multi = arm.decode_one(&0xe8fd8003u32.to_le_bytes(), 0).unwrap();
    assert!(multi.user_mode_registers);
    assert!(multi.writeback);
    assert_eq!(multi.to_string(), "ldm sp!, {r0, r1, pc} ^");
}
