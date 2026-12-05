//! Size, operands, alias identity and register access for A32/Thumb extensions.
use opstone::arm::{Arm, InstructionId as Id, Mode, OperandValue, Register as R};
use opstone::{Access, Backend, DecodeError, Endian, Flow};

#[test]
fn exclusive_pairs_and_ordinary_doublewords_use_different_selectors() {
    let a = Arm::new(Mode::Arm, Endian::Little);
    let p = a.decode_one(&0xe1b8_7f9f_u32.to_le_bytes(), 0).unwrap();
    assert_eq!(p.to_string(), "ldrexd r6, r7, [r8]");
    assert!(p.registers_written.contains(&R::R6));
    assert_eq!(p.operands[2].access, Access::READ);
    assert!(matches!(
        a.decode_one(&0xe1b8_ef9f_u32.to_le_bytes(), 0),
        Err(DecodeError::Invalid { .. })
    ));
    let s = a.decode_one(&0xe1c4_10f0_u32.to_le_bytes(), 0).unwrap();
    assert_eq!(s.to_string(), "strd r1, r2, [r4]");
    let t = Arm::new(Mode::Thumb, Endian::Little).with_v8(true);
    let x = t.decode_one(&[0xc8, 0xe8, 0xf6, 0x23], 0).unwrap();
    assert_eq!(x.to_string(), "stlexd r6, r2, r3, [r8]");
    assert_eq!(x.operands[3].access, Access::WRITE);
    assert_eq!(x.registers_written, [R::R6]);
}

#[test]
fn conditional_select_aliases_preserve_encoded_predicate() {
    let cpu = Arm::new(Mode::Thumb, Endian::Little)
        .with_v8(true)
        .with_mclass(true);
    let c = cpu.decode_one(&[0x52, 0xea, 0x22, 0x9e], 0).unwrap();
    assert_eq!(c.to_string(), "cinc lr, r2, lo");
    assert_eq!(c.id, Id::CSINC);
    assert_eq!(c.condition, Some(2));
    assert!(c.registers_read.contains(&R::CPSR));
    assert_eq!(c.operands.len(), 2);
    let s = cpu.decode_one(&[0x5f, 0xea, 0x3f, 0xae], 0).unwrap();
    assert_eq!(s.to_string(), "csetm lr, hs");
    assert_eq!(s.operands.len(), 1);
}

#[test]
fn long_shift_overlap_and_zero_immediate_keep_their_architectural_values() {
    let cpu = Arm::new(Mode::Thumb, Endian::Little)
        .with_v8(true)
        .with_mclass(true);
    let a = cpu.decode_one(&[0x5f, 0xea, 0x8d, 0x41], 0).unwrap();
    assert_eq!(a.to_string(), "uqrshll lr, r1, #0x30, r4");
    assert_eq!(a.operands[2].value, OperandValue::Immediate(48));
    assert_eq!(a.operands[0].access, Access::READ_WRITE);
    let s = cpu.decode_one(&[0x5e, 0xea, 0x2d, 0xcf], 0).unwrap();
    assert_eq!(s.id, Id::SQRSHR);
    assert_eq!(s.operands.len(), 2);
    let t = Arm::new(Mode::Thumb, Endian::Little);
    let ret = t.decode_one(&[0xde, 0xf3, 0, 0x8f], 0).unwrap();
    assert_eq!(ret.id, Id::SUBS);
    assert_eq!(ret.flow, Flow::Return);
    assert!(ret.operands.is_empty());
    assert_eq!(ret.to_string(), "eret");
    assert_eq!(ret.registers_written, [R::PC]);
}

#[test]
fn indexed_half_fma_retains_scalar_lane() {
    let a = Arm::new(Mode::Arm, Endian::Little);
    let i = a.decode_one(&0xfe00_0899_u32.to_le_bytes(), 0).unwrap();
    assert_eq!(i.to_string(), "vfmal.f16 d0, s1, s2[1]");
    assert_eq!(
        i.operands[2].value,
        OperandValue::VectorElement {
            reg: R::S2,
            lane: 1
        }
    );
}
