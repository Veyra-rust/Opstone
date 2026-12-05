use opstone::{
    riscv::{InstructionId as I, Mode, Operand, Register as R, RiscV},
    Backend, DecodeError,
};

#[test]
fn aliases_and_csr_preserve_encoded_operands() {
    let rv = RiscV::new(Mode::Rv32, false);
    let mv = rv.decode_one(&0x00058513u32.to_le_bytes(), 0x200).unwrap();
    assert_eq!(mv.id, I::ADDI);
    assert_eq!(mv.to_string(), "mv a0, a1");
    assert_eq!(
        mv.operands,
        [Operand::Register(R::A0), Operand::Register(R::A1)]
    );
    assert_eq!(mv.encoded_operands().last(), Some(&Operand::Immediate(0)));
    let csr = rv.decode_one(&0xc0002573u32.to_le_bytes(), 0).unwrap();
    assert_eq!(csr.id, I::CSRRS);
    assert_eq!(csr.to_string(), "rdcycle a0");
    assert_eq!(csr.encoded_operands()[1], Operand::Immediate(0xc00));
    for (word, mnem) in [
        (0x0330000fu32, "fence rw, rw"),
        (0x8330000f, "fence.tso"),
        (0x100f, "fence.i"),
    ] {
        let i = rv.decode_one(&word.to_le_bytes(), 0).unwrap();
        assert_eq!(i.to_string(), mnem);
        assert!(i.operands.is_empty());
    }
}
#[test]
fn memory_branch_displacements_and_float_rounding() {
    let rv = RiscV::new(Mode::Rv64, true);
    let i = rv.decode_one(&0xfe112a23u32.to_le_bytes(), 0x1000).unwrap();
    assert!(i.need_effective_addr);
    assert_eq!(i.to_string(), "sw ra, -0xc(sp)");
    assert_eq!(
        i.operands,
        [
            Operand::Register(R::RA),
            Operand::Memory {
                base: R::SP,
                displacement: -12
            }
        ]
    );
    let branch = rv.decode_one(&0xfe000ee3u32.to_le_bytes(), 0).unwrap();
    assert_eq!(branch.to_string(), "beqz zero, -4");
    assert_eq!(branch.branch_target(), Some(u64::MAX - 3));
    let f = rv.decode_one(&0x00311553u32.to_le_bytes(), 0).unwrap();
    assert_eq!(f.to_string(), "fadd.s fa0, ft2, ft3, rtz");
    assert_eq!(f.operands.len(), 3);
    assert_eq!(f.encoded_operands().len(), 4);
    assert!(matches!(
        rv.decode_one(&0x00315553u32.to_le_bytes(), 0),
        Err(DecodeError::Invalid { .. })
    ));
}
#[test]
fn rv32_only_compression_streams_and_truncation() {
    let rv = RiscV::new(Mode::Rv32, true);
    let c = [5, 0x20];
    let i = rv.decode_one(&c, 0x100).unwrap();
    assert_eq!(i.id, I::C_JAL);
    assert_eq!(i.branch_target(), Some(0x120));
    assert_eq!(i.implicit_writes().collect::<Vec<_>>(), [R::RA]);
    assert!(RiscV::new(Mode::Rv32, false).decode_one(&c, 0).is_err());
    assert!(RiscV::new(Mode::Rv64, true).decode_one(&c, 0).is_err());
    let data = [0x7d, 0x71, 0x02, 0x41, 0x13, 0, 0, 0, 3, 0, 0];
    let mut it = rv.instructions(&data, u64::MAX - 5);
    assert_eq!(
        it.next().unwrap().unwrap().to_string(),
        "c.addi16sp sp, -0x10"
    );
    let lw = it.next().unwrap().unwrap();
    assert_eq!(lw.to_string(), "c.lwsp sp, 0(sp)");
    assert!(!lw.need_effective_addr);
    assert_eq!(lw.operands.len(), 3);
    assert_eq!(it.next().unwrap().unwrap().id, I::ADDI);
    assert_eq!(
        it.next(),
        Some(Err(DecodeError::Truncated {
            address: 2,
            needed: 4,
            available: 3
        }))
    );
    assert!(it.next().is_none());
    for (buf, n) in [(&[][..], 2), (&[1], 2), (&[3], 4), (&[3, 0], 4)] {
        assert_eq!(
            rv.decode_one(buf, 8),
            Err(DecodeError::Truncated {
                address: 8,
                needed: n,
                available: buf.len()
            })
        );
    }
}
