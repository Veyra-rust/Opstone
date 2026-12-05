//! VFP, Advanced SIMD and M-profile register-list encodings.
use opstone::arm::{Arm, InstructionId as Id, Mode, OperandValue, Register as R};
use opstone::{Access, Backend, DecodeError, Endian};

#[test]
fn lookup_lists_have_the_pinned_d_register_boundaries() {
    let a = Arm::new(Mode::Arm, Endian::Little);
    let t = a.decode_one(&0xf3bf_0ac0_u32.to_le_bytes(), 0).unwrap();
    assert_eq!(t.to_string(), "vtbx.8 d0, {d31, fpinst2, mvfr0}, d0");
    assert!(matches!(
        t.operands[1].value,
        OperandValue::VectorList {
            first: R::D31,
            count: 3,
            ..
        }
    ));
    assert_eq!(t.operands[0].access, Access::READ_WRITE);
    assert!(matches!(
        a.decode_one(&0xf3bf_09c0_u32.to_le_bytes(), 0),
        Err(DecodeError::Invalid { .. })
    ));
    let s = a.decode_one(&0xf3f6_0320_u32.to_le_bytes(), 0).unwrap();
    assert_eq!(s.to_string(), "vshll.i16 q8, d16, #0x10");
    assert_eq!(s.operands[2].value, OperandValue::Immediate(16));
}

#[test]
fn multiple_transfers_clamp_lengths_and_alias_the_stack() {
    let a = Arm::new(Mode::Arm, Endian::Little);
    let i = a.decode_one(&0xed2d_8b10_u32.to_le_bytes(), 0).unwrap();
    assert_eq!(i.id, Id::VSTMDB);
    assert_eq!(i.mnemonic(), "vpush");
    assert!(matches!(
        i.operands[0].value,
        OperandValue::VectorList {
            first: R::D8,
            count: 8,
            ..
        }
    ));
    assert!(i.registers_read.contains(&R::SP) && i.registers_written.contains(&R::SP));
    let i = a.decode_one(&0xecb0_0b40_u32.to_le_bytes(), 0).unwrap();
    assert!(matches!(
        i.operands[1].value,
        OperandValue::VectorList { count: 16, .. }
    ));
    let i = a.decode_one(&0xed2d_8b03_u32.to_le_bytes(), 0).unwrap();
    assert_eq!(i.to_string(), "fstmdbx sp!, {d8}");
    assert_eq!(i.operands[0].access, Access::READ_WRITE);
}

#[test]
fn clear_lists_select_scalar_apsr_and_vector_vpr() {
    let t = Arm::new(Mode::Thumb, Endian::Little).with_v8(true);
    let i = t.decode_one(&[0x9f, 0xe8, 1, 0x80], 0).unwrap();
    assert_eq!(i.to_string(), "clrm {r0, apsr}");
    assert_eq!(i.operands[1].value, OperandValue::Register(R::APSR));
    let v = t.decode_one(&[0x9f, 0xec, 4, 0x0a], 0).unwrap();
    assert_eq!(v.to_string(), "vscclrm {s0, s1, s2, s3, vpr}");
    assert_eq!(v.registers_written.last(), Some(&R::VPR));
    let a = Arm::new(Mode::Thumb, Endian::Little);
    let l = a.decode_one(&[0x9f, 0xe8, 1, 0x80], 0).unwrap();
    assert_eq!(l.to_string(), "ldm.w pc, {r0, pc}");
}
