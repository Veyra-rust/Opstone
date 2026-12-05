use opstone::{
    xcore::{EncodedOperand, InstructionId, Memory, Operand, Register, XCore},
    Backend, DecodeError,
};

#[test]
fn packed_registers_and_implicit_effects() {
    use Register as R;
    let long = XCore.decode_one(&[0xf9, 0xfa, 0x02, 0x06], 0x1000).unwrap();
    assert_eq!(long.id, InstructionId::LMUL);
    assert_eq!(long.size, 4);
    assert_eq!(long.to_string(), "lmul r11, r0, r2, r5, r8, r10");
    assert_eq!(
        long.operands,
        [R::R11, R::R0, R::R2, R::R5, R::R8, R::R10].map(Operand::Register)
    );

    let get = XCore.decode_one(&[0xfe, 0x0f], 0).unwrap();
    assert_eq!(
        get.operands,
        [Operand::Register(R::R11), Operand::Register(R::ED)]
    );
    assert_eq!(get.registers_written, &[R::R11]);
    assert!(XCore.decode_one(&[0xec, 0x07], 0).unwrap().is_jump);
}

#[test]
fn fixed_and_encoded_memory_operands() {
    use Register as R;
    let load = XCore.decode_one(&[0xfe, 0x17], 0).unwrap();
    assert_eq!(load.to_string(), "ldw et, sp[4]");
    assert_eq!(
        load.operands,
        [
            Operand::Register(R::ET),
            Operand::Memory(Memory {
                base: R::SP,
                index: R::INVALID,
                displacement: 4,
                direction: 1,
            })
        ]
    );
    assert_eq!(load.registers_read, &[R::SP]);
    let indexed = XCore.decode_one(&[0x09, 0xfd, 0xec, 0xa7], 4).unwrap();
    assert_eq!(indexed.to_string(), "ldaw r8, r2[-9]");
    assert_eq!(indexed.operands, [Operand::Register(R::R8)]);
    assert_eq!(indexed.encoded_operands.len(), 3);
    assert!(indexed
        .encoded_operands
        .contains(&EncodedOperand::Immediate(9)));
}

#[test]
fn variable_lengths_and_iterator_boundaries() {
    let bytes = [0xfe, 0x17, 0xf9, 0xfa, 0x02, 0x06, 0xf9, 0xfa];
    let mut stream = XCore.instructions(&bytes, 0x1000);
    assert_eq!(stream.next().unwrap().unwrap().address, 0x1000);
    assert_eq!(stream.next().unwrap().unwrap().address, 0x1002);
    assert_eq!(
        stream.next(),
        Some(Err(DecodeError::Truncated {
            address: 0x1006,
            needed: 4,
            available: 2,
        }))
    );
    assert!(stream.next().is_none());
    assert!(matches!(
        XCore.decode_one(&[0xff; 4], 12),
        Err(DecodeError::Invalid { address: 12 })
    ));
}
