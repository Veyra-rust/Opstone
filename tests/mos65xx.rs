use opstone::mos65xx::{
    AddressMode, Cpu, Group, InstructionId, Mos65xx, Operand, Register, Syntax,
};
use opstone::{Backend, DecodeError};

#[test]
fn branch_targets_wrap_in_the_16_bit_program_counter() {
    let backend = Mos65xx::default();
    let instruction = backend.decode_one(&[0xd0, 0x80], 0x12_0000).unwrap();
    assert_eq!(instruction.operands, [Operand::Memory(0xff82)]);
    assert_eq!(instruction.to_string(), "bne 0xff82");
    assert_eq!(instruction.groups, [Group::Jump, Group::BranchRelative]);
    assert_eq!(instruction.registers_read, [Register::P]);
    assert!(instruction.registers_written.is_empty());
    let positive = backend.decode_one(&[0xf0, 1], u64::MAX).unwrap();
    assert_eq!(positive.operands, [Operand::Memory(2)]);
}

#[test]
fn bit_branch_keeps_its_instruction_family_and_two_distinct_addresses() {
    let backend = Mos65xx {
        cpu: Cpu::W65c02,
        syntax: Syntax::Motorola,
    };
    let instruction = backend.decode_one(&[0x2f, 0x7a, 0xfd], 0xbeef).unwrap();
    assert_eq!(instruction.id, InstructionId::BBR);
    assert_eq!(instruction.address_mode, AddressMode::ZpRel);
    assert_eq!(instruction.to_string(), "bbr2 $7a, $beef");
    let mut alternate = String::new();
    instruction
        .write_operands_with(Syntax::Default, &mut alternate)
        .unwrap();
    assert_eq!(alternate, "0x7a, 0xbeef");
    assert_eq!(
        instruction.operands,
        [Operand::Memory(0x7a), Operand::Memory(0xbeef)]
    );
}

#[test]
fn block_move_preserves_bank_order_and_register_effects() {
    let backend = Mos65xx {
        cpu: Cpu::W65816 {
            long_m: false,
            long_x: false,
        },
        ..Mos65xx::default()
    };
    let instruction = backend.decode_one(&[0x54, 0x12, 0x34], 0).unwrap();
    assert_eq!(instruction.address_mode, AddressMode::Block);
    assert_eq!(instruction.to_string(), "mvn 0x34, 0x12");
    assert_eq!(
        instruction.operands,
        [Operand::Memory(0x34), Operand::Memory(0x12)]
    );
    assert_eq!(
        instruction.registers_read,
        [Register::Acc, Register::X, Register::Y]
    );
    assert_eq!(
        instruction.registers_written,
        [Register::Acc, Register::X, Register::Y, Register::B]
    );
}

#[test]
fn accumulator_and_index_widths_advance_a_stream_independently() {
    for long_m in [false, true] {
        for long_x in [false, true] {
            let backend = Mos65xx {
                cpu: Cpu::W65816 { long_m, long_x },
                ..Mos65xx::default()
            };
            let mut bytes = vec![0xa9, 0x12];
            if long_m {
                bytes.push(0x34);
            }
            bytes.extend([0xa2, 0x56]);
            if long_x {
                bytes.push(0x78);
            }
            bytes.push(0xea);
            let records = backend
                .instructions(&bytes, 0x4000)
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            assert_eq!(records.len(), 3);
            assert_eq!(
                records[0].operands,
                [Operand::Immediate(if long_m { 0x3412 } else { 0x12 })]
            );
            assert_eq!(
                records[1].operands,
                [Operand::Immediate(if long_x { 0x7856 } else { 0x56 })]
            );
            assert_eq!(records[2].address, 0x4000 + bytes.len() as u64 - 1);
        }
    }
}

#[test]
fn iterator_reports_the_first_invalid_or_incomplete_instruction() {
    let backend = Mos65xx::default();
    assert_eq!(
        backend.decode_one(&[], 9),
        Err(DecodeError::Truncated {
            address: 9,
            needed: 1,
            available: 0
        })
    );
    for (bytes, error) in [
        (&[0xea, 0x02][..], DecodeError::Invalid { address: 0x11 }),
        (
            &[0xea, 0x4c, 0xff],
            DecodeError::Truncated {
                address: 0x11,
                needed: 3,
                available: 2,
            },
        ),
    ] {
        let mut stream = backend.instructions(bytes, 0x10);
        assert_eq!(stream.next().unwrap().unwrap().id, InstructionId::NOP);
        assert_eq!(stream.next(), Some(Err(error)));
        assert_eq!(stream.next(), None);
    }
}
