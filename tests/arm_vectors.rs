use opstone::arm::{Arm, InstructionId as Id, Mode, OperandValue, Register as R};
use opstone::{Backend, Endian};

#[test]
fn scalar_floating_point_uses_register_fields_and_expands_the_immediate() {
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let load = arm.decode_one(&0xeef00b08u32.to_le_bytes(), 0).unwrap();
    assert_eq!(load.id, Id::VMOV);
    assert_eq!(load.operands[1].value, OperandValue::FloatingPoint(3.0));
    assert_eq!(load.to_string(), "vmov.f64 d16, #3.000000e+00");
    let cmp = arm.decode_one(&0xeef50bc0u32.to_le_bytes(), 4).unwrap();
    assert_eq!(cmp.registers_read, [R::D16]);
    assert_eq!(cmp.registers_written, [R::FPSCR_NZCV]);
    assert!(cmp.updates_flags);
}

#[test]
fn neon_register_encoding_in_arm_and_thumb_modes() {
    for (mode, endian, bytes) in [
        (Mode::Arm, Endian::Little, [0x50, 0x4c, 0x08, 0xf2]),
        (Mode::Thumb, Endian::Big, [0xef, 0x08, 0x4c, 0x50]),
    ] {
        let i = Arm::new(mode, endian).decode_one(&bytes, 0x1000).unwrap();
        assert_eq!(i.id, Id::VFMA);
        assert_eq!(i.to_string(), "vfma.f32 q2, q4, q0");
        assert_eq!(i.registers_read, [R::Q2, R::Q4, R::Q0]);
        assert_eq!(i.registers_written, [R::Q2]);
    }
}
