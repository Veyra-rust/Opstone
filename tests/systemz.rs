use opstone::{
    systemz::{Length, Memory, Operand, Register, SystemZ},
    Backend, DecodeError,
};

#[test]
fn displacements_and_lengths_preserve_memory_structure() {
    let add = SystemZ.decode_one(&[0x5a, 0x01, 0xff, 0xff], 10).unwrap();
    assert_eq!(add.id.name(), Some("a"));
    assert_eq!(
        add.operands,
        [
            Operand::Register(Register(1)),
            Operand::Memory(Memory {
                base: Some(Register(16)),
                index: Some(Register(2)),
                displacement: 4095,
                length: None
            }),
        ]
    );
    let mvc = SystemZ
        .decode_one(&[0xd2, 0xff, 0x10, 0, 0, 0], 14)
        .unwrap();
    assert_eq!(
        mvc.operands,
        [
            Operand::Memory(Memory {
                base: Some(Register(2)),
                index: None,
                displacement: 0,
                length: Some(Length::Constant(256))
            }),
            Operand::Immediate(0),
        ]
    );
    assert_eq!(mvc.to_string(), "mvc 0(0x100, %r1), 0");
}

#[test]
fn branch_target_wraps_from_instruction_address() {
    let branch = SystemZ.decode_one(&[0xa7, 0xf4, 0xff, 0xfe], 2).unwrap();
    assert_eq!(branch.to_string(), "j -2");
    assert_eq!(branch.operands, [Operand::Immediate(-2)]);
}

#[test]
fn mixed_lengths_stop_at_partial_final_instruction() {
    let data = [0x18, 0x01, 0x5a, 0, 0, 0, 0xd2, 0, 0, 0, 0, 0, 0xec, 0x18];
    let mut stream = SystemZ.instructions(&data, 0x20);
    for (pc, size) in [(0x20, 2), (0x22, 4), (0x26, 6)] {
        let i = stream.next().unwrap().unwrap();
        assert_eq!((i.address, i.size), (pc, size));
    }
    assert_eq!(
        stream.next(),
        Some(Err(DecodeError::Truncated {
            address: 0x2c,
            needed: 6,
            available: 2,
        }))
    );
    assert!(stream.next().is_none());
    assert_eq!(
        SystemZ.decode_one(&[0, 0], 8),
        Err(DecodeError::Invalid { address: 8 })
    );
}
