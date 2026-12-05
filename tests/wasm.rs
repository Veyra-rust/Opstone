use opstone::wasm::{Group, InstructionId, OperandValue, Wasm};
use opstone::{Backend, DecodeError};

#[test]
fn memory_fields_keep_their_individual_leb_widths() {
    let i = Wasm.decode_one(&[0x28, 0x82, 0, 0xac, 2], 0x1234).unwrap();
    assert_eq!(i.group, Group::Memory);
    assert_eq!(i.operands[0].value, OperandValue::VarUint32(2));
    assert_eq!(i.operands[1].value, OperandValue::VarUint32(300));
    assert_eq!((i.operands[0].size, i.operands[1].size, i.size), (2, 2, 5));
    assert_eq!(i.to_string(), "i32.load 0x2, 0x12c");
}

#[test]
fn branch_tables_preserve_all_labels_and_the_full_virtual_address() {
    let bytes = [0x0e, 0x82, 0, 0x80, 1, 5, 0xff, 1, 0x0b];
    let pc = 0x1_0000_0010;
    let stream = Wasm
        .instructions(&bytes, pc)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        stream[0].operands[0].value,
        OperandValue::BranchTable {
            address: pc + 3,
            targets: vec![128, 5],
            default_target: 255
        }
    );
    assert_eq!(stream[0].to_string(), "br_table 0x2, [0x13], 0xff");
    assert_eq!(stream[1].address, pc + 8);
    assert_eq!(stream[1].id, InstructionId::END);
}

#[test]
fn invalid_and_incomplete_operands_have_no_partial_record() {
    let cases = [
        (&[0x6][..], DecodeError::Invalid { address: 9 }),
        (
            &[0x41, 0xff, 0xff, 0xff, 0xff, 0x10],
            DecodeError::Invalid { address: 9 },
        ),
        (
            &[0x28, 2],
            DecodeError::Truncated {
                address: 9,
                needed: 3,
                available: 2,
            },
        ),
        (
            &[0x0e, 2, 0, 1],
            DecodeError::Truncated {
                address: 9,
                needed: 5,
                available: 4,
            },
        ),
        (
            &[0x44, 0xff],
            DecodeError::Truncated {
                address: 9,
                needed: 9,
                available: 2,
            },
        ),
    ];
    for (bytes, error) in cases {
        assert_eq!(Wasm.decode_one(bytes, 9), Err(error));
    }
}

#[test]
fn numeric_operands_follow_the_pinned_detail_types() {
    let max = Wasm
        .decode_one(&[0x42, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1], 0)
        .unwrap();
    assert_eq!(max.operands[0].value, OperandValue::VarUint64(u64::MAX));
    let constant = Wasm.decode_one(&[0x43, 1, 0, 0, 0], 0).unwrap();
    assert_eq!(constant.to_string(), "f32.const 0x 1");
    assert_eq!(
        Wasm.decode_one(&[2, 0x40], 0).unwrap().to_string(),
        "block -1"
    );
}
