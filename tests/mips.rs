use opstone::{
    mips::{InstructionId as I, Mips, Mode, Operand, Register as R},
    Backend, DecodeError, Endian,
};

#[test]
fn aliases_address_arithmetic_and_memory_are_structured() {
    let little = Mips::new(Mode::MIPS32, Endian::Little);
    let big = Mips::new(Mode::MIPS32, Endian::Big);
    for (word, id, text) in [
        (0u32, I::NOP, "nop"),
        (0x00801025, I::MOVE, "move $v0, $a0"),
        (0x1000fffe, I::B, "b 0xffc"),
        (0x8fa4fff0, I::LW, "lw $a0, -0x10($sp)"),
    ] {
        let i = little.decode_one(&word.to_le_bytes(), 0x1000).unwrap();
        assert_eq!(i.id, id);
        assert_eq!(i.to_string(), text);
        assert_eq!(i, big.decode_one(&word.to_be_bytes(), 0x1000).unwrap());
    }
    let i = little.decode_one(&0x8fa4fff0u32.to_le_bytes(), 0).unwrap();
    assert_eq!(
        i.operands,
        [
            Operand::Register(R::A0),
            Operand::Memory {
                base: R::SP,
                displacement: -16
            }
        ]
    );
    let branch = little.decode_one(&0x1000fffeu32.to_le_bytes(), 0).unwrap();
    assert_eq!(branch.operands, [Operand::Immediate(-4)]);
    let mult = little.decode_one(&0x00640018u32.to_le_bytes(), 0).unwrap();
    assert_eq!(mult.implicit_writes().collect::<Vec<_>>(), [R(45), R(45)]);
}

#[test]
fn width_release_six_and_register_constraints() {
    let le = Endian::Little;
    let mips32 = Mips::new(Mode::MIPS32, le);
    let mips64 = Mips::new(Mode::MIPS64, le);
    assert_eq!(
        mips64.decode_one(&[255; 4], 0).unwrap().to_string(),
        "sd $ra, -1($ra)"
    );
    assert!(matches!(
        mips32.decode_one(&[255; 4], 0),
        Err(DecodeError::Invalid { .. })
    ));
    let r6 = Mips::new(Mode::MIPS32R6, le);
    assert_eq!(
        r6.decode_one(&0x1c640001u32.to_le_bytes(), 0)
            .unwrap()
            .to_string(),
        "bltuc $v1, $a0, 4"
    );
    let rdhwr = 0x7c02e83bu32;
    assert_eq!(
        mips32.decode_one(&rdhwr.to_le_bytes(), 0).unwrap().id,
        I::RDHWR
    );
    assert!(mips32
        .decode_one(&(rdhwr ^ (1 << 11)).to_le_bytes(), 0)
        .is_err());
    assert!(Mode::from_bits(2).is_none());
}

#[test]
fn micro_endian_parcels_mixed_widths_and_truncation() {
    let le = Mips::new(Mode::MIPS32 | Mode::MICRO, Endian::Little);
    let be = Mips::new(Mode::MIPS32 | Mode::MICRO, Endian::Big);
    let little = [0x3b, 0xe8, 0, 0x94, 0x9a, 2, 0, 0x94, 0];
    let big = [0xe8, 0x3b, 0x94, 0, 2, 0x9a, 0x94, 0, 0];
    let items: Vec<_> = le.instructions(&little, u64::MAX - 1).collect();
    assert_eq!(
        items,
        be.instructions(&big, u64::MAX - 1).collect::<Vec<_>>()
    );
    let (s, l) = (items[0].as_ref().unwrap(), items[1].as_ref().unwrap());
    assert_eq!(
        (s.size, s.to_string()),
        (2, "sw16 $zero, 0x2c($v1)".to_owned())
    );
    assert_eq!(
        (l.address, l.size, l.to_string()),
        (0, 4, "b 0x534".to_owned())
    );
    assert_eq!(
        items[2],
        Err(DecodeError::Truncated {
            address: 4,
            needed: 4,
            available: 3
        })
    );
    assert_eq!(
        le.decode_one(&[], 0),
        Err(DecodeError::Truncated {
            address: 0,
            needed: 2,
            available: 0
        })
    );
}
