use opstone::{
    tms320c64x::{
        Displacement, FunctionalUnit, InstructionId as I, Modification, Operand, Register as R,
        Tms320C64x,
    },
    Backend, DecodeError, Endian,
};

fn big() -> Tms320C64x {
    Tms320C64x {
        endian: Endian::Big,
        detail: true,
    }
}

#[test]
fn predicate_parallel_and_memory_transfer_units() {
    let pred = big()
        .decode_one(&0x81ac8843u32.to_be_bytes(), 0x1004)
        .unwrap();
    assert_eq!(pred.condition, Some(R::A1));
    assert!(!pred.condition_zero);
    assert!(pred.parallel);
    assert_eq!(
        pred.unit,
        FunctionalUnit {
            unit: 1,
            side: 2,
            crosspath: 0
        }
    );
    assert_eq!(pred.to_string(), "[ a1] add.D2 b11, b4, b3\t||");
    let mem = big().decode_one(&0x02903296u32.to_be_bytes(), 0).unwrap();
    let [Operand::Memory(m), Operand::Register(R::B5)] = mem.operands[..] else {
        panic!("expected memory and register")
    };
    assert_eq!(
        (
            m.base,
            m.displacement,
            m.unit,
            m.scaled,
            m.forward,
            m.modification
        ),
        (
            R::A4,
            Displacement::Constant(1),
            2,
            true,
            true,
            Modification::Pre
        )
    );
    assert_eq!(mem.to_string(), "ldbu.D1T2 *++a4[1], b5");
    let pair = big().decode_one(&0x0b0c8b24u32.to_be_bytes(), 0).unwrap();
    assert_eq!(pair.operands[1], Operand::RegisterPair(R::A22));
    assert_eq!(pair.to_string(), "ldndw.D1T1 *+a3(a4), a23:a22");
}

#[test]
fn aliases_and_fetch_packet_branch_targets() {
    for (word, id, canonical, text) in [
        (0x00000058u32, I::MV, I::ADD, "MV.L1 a0, a0"),
        (0x001f0058, I::SUB, I::ADD, "SUB.L1 a7, 8, a0"),
        (0x00000378, I::SWAP2, I::PACKLH2, "SWAP2.L1 a0, a0"),
    ] {
        let record = Tms320C64x::default()
            .decode_one(&word.to_le_bytes(), 0)
            .unwrap();
        assert_eq!(
            (record.id, record.canonical_id, record.to_string().as_str()),
            (id, canonical, text)
        );
    }
    let branch = big().decode_one(&0x10u32.to_be_bytes(), 0x101c).unwrap();
    assert_eq!(branch.operands, [Operand::Immediate(0x1000)]);
    assert!(branch.groups.contains(&1));
}

#[test]
fn basic_rendering_and_truncated_streams() {
    let basic = Tms320C64x {
        detail: false,
        ..big()
    };
    let i = basic.decode_one(&0x81ac8843u32.to_be_bytes(), 0).unwrap();
    assert_eq!(i.to_string(), "add b11, b4, b3");
    let buf = [0, 0, 0, 0, 0xff, 0xff];
    let backend = big();
    let mut stream = backend.instructions(&buf, 0x200);
    assert_eq!(stream.next().unwrap().unwrap().id, I::NOP);
    assert_eq!(
        stream.next().unwrap(),
        Err(DecodeError::Truncated {
            address: 0x204,
            needed: 4,
            available: 2
        })
    );
    assert!(stream.next().is_none());
}
