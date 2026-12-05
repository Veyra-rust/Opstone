use opstone::{
    powerpc::{Group, InstructionId as I, Mode, Operand, PowerPc, Register as R, Syntax},
    Backend, DecodeError, Endian,
};

#[test]
fn memory_syntax_and_record_bit() {
    let isa = PowerPc::new(Mode::PPC64, Endian::Big);
    let i = isa
        .decode_one(&0x8064fff0u32.to_be_bytes(), 0x1000)
        .unwrap();
    assert_eq!(i.to_string(), "lwz r3, -0x10(r4)");
    assert_eq!(
        i.operands,
        [
            Operand::Register(R::R3),
            Operand::Memory {
                base: R::R4,
                displacement: -16
            }
        ]
    );
    let mut numeric = String::new();
    i.write_operands(&mut numeric, Syntax::Numeric).unwrap();
    assert_eq!(numeric, "3, -0x10(4)");
    let i = isa.decode_one(&0x7c832379u32.to_be_bytes(), 0).unwrap();
    assert!(i.updates_cr0);
    assert_eq!(i.implicit_writes().collect::<Vec<_>>(), [R::CR0]);
    assert_eq!(i.to_string(), "or. r3, r4, r4");
    let mr = isa.decode_one(&0x7c832378u32.to_be_bytes(), 0).unwrap();
    assert_eq!(mr.id, I::MR);
    assert_eq!(
        mr.operands,
        [Operand::Register(R::R3), Operand::Register(R::R4)]
    );
}
#[test]
fn conditional_branch_links_targets_and_hints() {
    let isa = PowerPc::new(Mode::PPC32, Endian::Little);
    let i = isa.decode_one(&0x4086fffcu32.to_le_bytes(), 0).unwrap();
    assert_eq!(i.id, I::BNE);
    assert_eq!(i.branch_condition, 68);
    assert_eq!(i.branch_hint, 0);
    assert_eq!(
        i.operands,
        [Operand::Register(R::CR1), Operand::Immediate(-4)]
    );
    assert_eq!(i.to_string(), "bne cr1, 0xfffffffffffffffc");
    assert_eq!(i.groups().collect::<Vec<_>>(), [Group::JUMP]);
    assert_eq!(i.implicit_writes().collect::<Vec<_>>(), [R::CTR]);
    let h = isa
        .decode_one(&0x41c60008u32.to_le_bytes(), 0x1000)
        .unwrap();
    assert_eq!(h.branch_hint, 2);
    assert_eq!(h.to_string(), "beq- cr1, 0x1008");
}
#[test]
fn extension_priority_truncation_and_stream_boundaries() {
    let isa = PowerPc::new(Mode::PAIRED_SINGLE, Endian::Big);
    let i = isa.decode_one(&0x10000000u32.to_be_bytes(), 0).unwrap();
    assert_eq!(i.to_string(), "ps_cmpu0 cr0, f0, f0");
    let q = PowerPc::new(Mode::QPX | Mode::PAIRED_SINGLE, Endian::Big);
    assert_eq!(
        q.decode_one(&2u32.to_be_bytes(), 0).unwrap().to_string(),
        "qvfxxmadds q0, q0, q0, q0"
    );
    let i = isa
        .instructions(&[0x60, 0, 0, 0, 0x60, 0], u64::MAX - 3)
        .collect::<Vec<_>>();
    assert_eq!(i[0].as_ref().unwrap().id, I::NOP);
    assert_eq!(
        i[1],
        Err(DecodeError::Truncated {
            address: 0,
            needed: 4,
            available: 2
        })
    );
    assert_eq!(
        isa.decode_one(&[0; 4], 44),
        Err(DecodeError::Invalid { address: 44 })
    );
    assert!(Mode::from_bits(32).is_none());
    assert!(Mode::from_bits(64).is_none());
}
