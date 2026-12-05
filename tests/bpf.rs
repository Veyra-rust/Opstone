use opstone::{
    bpf::{Bpf, Group, InstructionId as Id, Mode, OperandValue as V, Register as R},
    Access, Backend, DecodeError, Endian, Flow,
};

#[test]
fn extended_double_word_endianness_and_truncation() {
    for (endian, lo, hi) in [
        (
            Endian::Little,
            [0xef, 0xcd, 0xab, 0x89],
            [0x67, 0x45, 0x23, 0xf1],
        ),
        (
            Endian::Big,
            [0x89, 0xab, 0xcd, 0xef],
            [0xf1, 0x23, 0x45, 0x67],
        ),
    ] {
        let b = Bpf::new(Mode::Extended, endian);
        let bytes = [[0x18, 0xa3, 0xee, 0xff], lo, [0xff; 4], hi].concat();
        let i = b.decode_one(&bytes, 0x1000).unwrap();
        assert_eq!(i.id, Id::LDDW);
        assert_eq!(i.size, 16);
        assert_eq!(i.address, 0x1000);
        assert_eq!(i.to_string(), "lddw r3, 0xf123456789abcdef");
        assert_eq!(i.operands[1].value, V::Immediate(0xf123456789abcdef));
        assert_eq!(i.registers_access(), (vec![], vec![R::R3]));
        for n in 0..16 {
            assert_eq!(
                b.decode_one(&bytes[..n], 7),
                Err(DecodeError::Truncated {
                    address: 7,
                    needed: if n < 8 { 8 } else { 16 },
                    available: n
                })
            );
        }
        let mut invalid = bytes;
        invalid[1] = 0x0a;
        assert_eq!(
            b.decode_one(&invalid, 9),
            Err(DecodeError::Invalid { address: 9 })
        );
    }
}

#[test]
fn classic_branches_memory_and_implicit_roles() {
    let b = Bpf::new(Mode::Classic, Endian::Big);
    let i = b
        .decode_one(&[0, 0x1d, 2, 1, 0xff, 0xff, 0xff, 0xff], u64::MAX - 7)
        .unwrap();
    assert_eq!(i.to_string(), "jeq x, +0x2, +0x1");
    assert_eq!(i.flow(), Flow::Conditional);
    assert_eq!(i.branch_targets(), (Some(16), Some(8)));
    assert_eq!(i.implicit_read(), Some(R::A));
    assert_eq!(i.registers_access(), (vec![R::A, R::X], vec![]));
    for (op, id, mnem) in [
        (0xa1, Id::LDX, "ldx 4*([0xff]&0xf)"),
        (0x62, Id::ST, "st m[0xff]"),
        (0x80, Id::LD, "ld #len"),
    ] {
        let i = b.decode_one(&[0, op, 0, 0, 0, 0, 0, 0xff], 0).unwrap();
        assert_eq!(i.id, id);
        assert_eq!(i.to_string(), mnem);
    }
    assert!(b.decode_one(&[0, 2, 0, 0, 0, 0, 0, 0], 0).is_err());
}

#[test]
fn extended_signed_branch_target_and_frame_pointer_access() {
    let b = Bpf::new(Mode::Extended, Endian::Little);
    let mem = b
        .decode_one(&[0x79, 0xa1, 0xf8, 0xff, 0, 0, 0, 0], 0)
        .unwrap();
    assert_eq!(mem.to_string(), "ldxdw r1, [r10+0xfff8]");
    assert_eq!(mem.operands[0].access, Access::WRITE);
    assert_eq!(
        mem.operands[1].value,
        V::Memory {
            base: Some(R::R10),
            displacement: 0xfff8
        }
    );
    assert_eq!(mem.registers_access(), (vec![R::R10], vec![R::R1]));
    let branch = b
        .decode_one(&[5, 0, 0xfe, 0xff, 0, 0, 0, 0], 0x1000)
        .unwrap();
    assert_eq!(branch.to_string(), "jmp +0xfffe");
    assert_eq!(branch.branch_targets(), (Some(0xff8), None));
    let invalid = [0x8d, 0, 0, 0, 0xff, 0xff, 0xff, 0xff];
    assert!(matches!(
        b.decode_one(&invalid, 0),
        Err(DecodeError::Invalid { .. })
    ));
    let bytes = [
        [0xdc, 0x02, 0, 0, 0x20, 0, 0, 0],
        [0x95, 0, 0, 0, 0, 0, 0, 0],
        invalid,
    ]
    .concat();
    let mut iter = b.instructions(&bytes, u64::MAX - 7);
    assert_eq!(iter.next().unwrap().unwrap().to_string(), "be32 r2");
    let exit = iter.next().unwrap().unwrap();
    assert_eq!(exit.address, 0);
    assert_eq!(exit.group, Group::Return);
    assert_eq!(exit.implicit_read(), Some(R::R0));
    assert_eq!(iter.next(), Some(Err(DecodeError::Invalid { address: 8 })));
    assert!(iter.next().is_none());
}
