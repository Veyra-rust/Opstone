use opstone::arm::{Arm, InstructionId as Id, Mode, OperandValue, Register as R};
use opstone::{Backend, DecodeError, Endian};

#[test]
fn advanced_simd_expands_signed_bitmasks_and_fp_values() {
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let mov = arm.decode_one(&0xf387_2e3fu32.to_le_bytes(), 0).unwrap();
    assert_eq!(mov.id, Id::VMOV);
    assert_eq!(mov.to_string(), "vmov.i64 d2, #0xffffffffffffffff");
    assert_eq!(mov.operands[1].value, OperandValue::Immediate(-1));
    assert_eq!(mov.registers_written, [R::D2]);
    assert!(!mov.writeback);
    let mov = arm.decode_one(&0xf387_2f5fu32.to_le_bytes(), 0).unwrap();
    assert_eq!(mov.operands[1].value, OperandValue::FloatingPoint(-1.9375));
    assert_eq!(mov.to_string(), "vmov.f32 q1, #-1.937500e+00");
    let logic = arm.decode_one(&0xf382_235bu32.to_le_bytes(), 0).unwrap();
    assert_eq!(logic.id, Id::VORR);
    assert_eq!(logic.operands[1].value, OperandValue::Immediate(0xab00));
    assert_eq!(logic.registers_read, [R::Q1]);
    assert!(logic.writeback);
    for word in [0xf387_2f3fu32, 0xf387_3e7fu32] {
        assert!(matches!(
            arm.decode_one(&word.to_le_bytes(), 0),
            Err(DecodeError::Invalid { .. })
        ));
    }
}

#[test]
fn mve_ties_the_destination_and_neon_fallback_uses_the_high_q_bank() {
    let thumb = Arm::new(Mode::Thumb, Endian::Big).with_mclass(true);
    let mvn = thumb.decode_one(&[0xef, 0x80, 0, 0x71], 0).unwrap();
    assert_eq!(mvn.to_string(), "vmvn.i32 q0, #1");
    assert_eq!(mvn.registers_read, [R::Q0]);
    assert_eq!(mvn.registers_written, [R::Q0]);
    assert!(mvn.writeback);
    let high = thumb.decode_one(&[0xef, 0xc0, 0, 0x71], 0).unwrap();
    assert_eq!(high.to_string(), "vmvn.i32 q8, #1");
    assert!(high.registers_read.is_empty());
    assert!(!high.writeback);
}
