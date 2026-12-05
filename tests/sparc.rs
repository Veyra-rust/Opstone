use opstone::{
    sparc::{Hint, InstructionId as I, Mode, Operand, Register as R, Sparc},
    Backend, DecodeError,
};

#[test]
fn delay_slot_aliases_and_signed_branch_targets() {
    let sp = Sparc::default();
    for (word, id, text) in [
        (0x81c7e008u32, I::RET, "ret"),
        (0x81c3e008, I::RETL, "retl"),
        (0x01000000, I::NOP, "nop"),
        (0x10800001, I::B, "ba 0x1004"),
    ] {
        let i = sp.decode_one(&word.to_be_bytes(), 0x1000).unwrap();
        assert_eq!(i.id, id);
        assert_eq!(i.to_string(), text);
    }
    let i = sp.decode_one(&0x12bfffffu32.to_be_bytes(), 0).unwrap();
    assert_eq!(i.mnemonic(), "bne");
    assert_eq!(i.operands, [Operand::Immediate(-4)]);
    assert_eq!(i.cc.name(), Some("ne"));
    assert_eq!(i.hint, Hint(0));
}
#[test]
fn memory_registers_and_partial_rd_spelling() {
    let sp = Sparc::new(Mode::V9);
    let i = sp.decode_one(&0xd44e0016u32.to_be_bytes(), 0).unwrap();
    assert_eq!(i.to_string(), "ldsb [%i0+%l6], %o2");
    assert_eq!(
        i.operands,
        [
            Operand::Memory {
                base: R::I0,
                index: Some(R::L6),
                displacement: 0
            },
            Operand::Register(R::O2)
        ]
    );
    let r = sp.decode_one(&0x81400000u32.to_be_bytes(), 0).unwrap();
    assert_eq!(r.id, I::RD);
    assert_eq!(r.to_string(), "rd %y, ");
    assert!(r.operands.is_empty());
    assert_eq!(r.implicit_reads().collect::<Vec<_>>(), [R::Y]);
}
#[test]
fn fixed_width_big_endian_streams_stop_at_first_error() {
    let sp = Sparc::default();
    let mut it = sp.instructions(
        &[0x01, 0, 0, 0, 0x81, 0xc7, 0xe0, 0x08, 0x81, 0xc7, 0xe0],
        u64::MAX - 3,
    );
    assert_eq!(it.next().unwrap().unwrap().id, I::NOP);
    assert_eq!(it.next().unwrap().unwrap().address, 0);
    assert_eq!(
        it.next(),
        Some(Err(DecodeError::Truncated {
            address: 4,
            needed: 4,
            available: 3
        }))
    );
    assert!(it.next().is_none());
    assert!(matches!(
        sp.decode_one(&[0xff; 4], 0),
        Err(DecodeError::Invalid { address: 0 })
    ));
}
