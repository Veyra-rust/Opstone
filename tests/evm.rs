use opstone::evm::{Evm, Group, InstructionId};
use opstone::{Backend, DecodeError, InstructionSize};

#[test]
fn push_preserves_all_32_bytes_and_next_address() {
    let mut code = vec![0x7f];
    code.extend(0..32);
    code.push(0);
    let stream = Evm
        .instructions(&code, u64::MAX - 15)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(stream[0].size(), 33);
    assert_eq!(stream[0].push_immediate(), Some(&code[1..33]));
    assert_eq!(
        stream[0].to_string(),
        "push32 000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    );
    assert_eq!(stream[1].id, InstructionId::STOP);
    assert_eq!(stream[1].address, 17);
    assert_eq!(stream[1].groups().collect::<Vec<_>>(), [Group::Halt]);
}

#[test]
fn stack_effects_and_reference_groups_are_ordered() {
    let add = Evm.decode_one(&[1], 0).unwrap();
    assert_eq!((add.stack_pop(), add.stack_push(), add.fee()), (2, 1, 3));
    assert_eq!(
        add.groups().collect::<Vec<_>>(),
        [Group::StackRead, Group::StackWrite, Group::Math]
    );
    assert_eq!(
        Evm.decode_one(&[0x55], 0)
            .unwrap()
            .groups()
            .collect::<Vec<_>>(),
        [Group::StackRead, Group::StorageWrite]
    );
}

#[test]
fn reserved_bytes_and_incomplete_immediates_terminate_the_stream() {
    assert_eq!(
        Evm.decode_one(&[0x5f], 3),
        Err(DecodeError::Invalid { address: 3 })
    );
    let buffer = [0x60, 0, 0x62, 0x12];
    let mut stream = Evm.instructions(&buffer, 8);
    assert_eq!(stream.next().unwrap().unwrap().to_string(), "push1 00");
    assert_eq!(
        stream.next().unwrap(),
        Err(DecodeError::Truncated {
            address: 10,
            needed: 4,
            available: 2
        })
    );
    assert_eq!(stream.next(), None);
}
