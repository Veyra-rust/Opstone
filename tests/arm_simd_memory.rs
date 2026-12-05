use opstone::{
    arm::{Arm, InstructionId as Id, Mode, OperandValue as V, Register as R},
    Backend, DecodeError, Endian,
};

#[test]
fn structure_lists_alignment_and_updates() {
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let i = arm
        .decode_one(&0xf460_0a65u32.to_le_bytes(), 0x1000)
        .unwrap();
    assert_eq!(i.id, Id::VLD1);
    assert_eq!(i.to_string(), "vld1.16 {d16, d17}, [r0:0x80], r5");
    let V::VectorList {
        first,
        count,
        stride,
        lane,
        all_lanes,
    } = i.operands[0].value
    else {
        panic!("expected vector list")
    };
    assert_eq!(
        (first, count, stride, lane, all_lanes),
        (R::D16, 2, 1, None, false)
    );
    let V::Memory(m) = i.operands[1].value else {
        panic!("expected memory")
    };
    assert_eq!(
        (m.base, m.index, m.alignment, m.post_index),
        (R::R0, Some(R::R5), 128, true)
    );
    assert!(
        i.writeback && i.registers_written.contains(&R::R0) && i.registers_read.contains(&R::R5)
    );
    let thumb = Arm::new(Mode::Thumb, Endian::Little);
    let t = thumb.decode_one(&[0x60, 0xf9, 0x65, 0x0a], 0x1002).unwrap();
    assert_eq!(t.operands, i.operands);
    assert_eq!(t.to_string(), i.to_string());
}

#[test]
fn lanes_duplicates_and_invalid_fields() {
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let i = arm.decode_one(&0xf4a0_05efu32.to_le_bytes(), 0).unwrap();
    assert_eq!(i.to_string(), "vld2.16 {d0[3], d2[3]}, [r0]");
    assert!(i.operands[0].access.reads() && i.operands[0].access.writes());
    let dup = arm.decode_one(&0xf4a0_0fdfu32.to_le_bytes(), 0).unwrap();
    assert_eq!(
        dup.to_string(),
        "vld4.32 {d0[], d1[], d2[], d3[]}, [r0:0x80]"
    );
    assert!(!dup.operands[0].access.reads());
    let store = arm.decode_one(&0xf400_010du32.to_le_bytes(), 0).unwrap();
    assert_eq!(store.to_string(), "vst4.8 {d0, d2, d4, d6}, [r0]!");
    for word in [0xf4a0_0e1fu32, 0xf4a0_001f, 0xf420_07af, 0xf4e0_f10f] {
        assert!(matches!(
            arm.decode_one(&word.to_le_bytes(), 0),
            Err(DecodeError::Invalid { .. })
        ));
    }
}
