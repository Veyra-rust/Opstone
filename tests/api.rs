use opstone::aarch64::{Access, Endian, InstructionId, Memory, OperandValue, Register};
use opstone::{AArch64, Backend, DecodeError};

#[test]
fn aliases_keep_the_encoded_id_and_select_the_operand_view() {
    let bytes = 0xeb02003fu32.to_le_bytes();
    let alias = AArch64::default().decode_one(&bytes, 0).unwrap();
    assert_eq!(alias.id, InstructionId::SUBS);
    assert_eq!(alias.alias_id, Some(InstructionId::ALIAS_CMP));
    assert_eq!(alias.to_string(), "cmp x1, x2");
    assert_eq!(alias.operands.len(), 2);
    assert_eq!(alias.registers_read, [Register::X1, Register::X2]);
    assert_eq!(alias.registers_written, [Register::NZCV]);
    assert!(alias.updates_flags);
    let real = AArch64 {
        real_operands: true,
        ..Default::default()
    }
    .decode_one(&bytes, 0)
    .unwrap();
    assert_eq!(real.to_string(), alias.to_string());
    assert_eq!(
        real.operands[0].value,
        OperandValue::Register(Register::XZR)
    );
    assert_eq!(real.operands[0].access, Access::WRITE);
}
#[test]
fn unsigned_formatting_preserves_the_signed_memory_operand() {
    let bytes = [0x20, 0xf0, 0x5f, 0xf8];
    let insn = AArch64 {
        unsigned_immediates: true,
        ..Default::default()
    }
    .decode_one(&bytes, 0)
    .unwrap();
    assert_eq!(insn.to_string(), "ldur x0, [x1, #0xffffffffffffffff]");
    assert_eq!(
        insn.operands[1].value,
        OperandValue::Memory(Memory {
            base: Some(Register::X1),
            index: None,
            displacement: -1
        })
    );
    assert_eq!(insn.operands[1].access, Access::READ);
    let negative = AArch64::default()
        .decode_one(&0x92800020u32.to_le_bytes(), 0)
        .unwrap();
    assert_eq!(negative.operands[1].value, OperandValue::Immediate(-2));
}
#[test]
fn post_index_exposes_the_base_update_and_load() {
    let insn = AArch64::default()
        .decode_one(&0xf85f8420u32.to_le_bytes(), 0x1000)
        .unwrap();
    assert_eq!(insn.to_string(), "ldr x0, [x1], #-8");
    assert!(insn.writeback && insn.post_index);
    assert_eq!(insn.registers_read, [Register::X1]);
    assert_eq!(insn.registers_written, [Register::X1, Register::X0]);
}
#[test]
fn branches_wrap_and_page_relative_operands_align_the_pc() {
    let engine = AArch64::default();
    let insn = engine.decode_one(&0x17ffffffu32.to_le_bytes(), 0).unwrap();
    assert_eq!(insn.to_string(), "b 0xfffffffffffffffc");
    assert_eq!(insn.operands[0].value, OperandValue::Immediate(-4));
    let page = engine
        .decode_one(&0xf0000000u32.to_le_bytes(), 0x1023)
        .unwrap();
    assert_eq!(page.operands[1].value, OperandValue::Immediate(0x4000));
    let offset = AArch64 {
        relative_offsets: true,
        ..engine
    }
    .decode_one(&0x94000001u32.to_le_bytes(), 0x1000)
    .unwrap();
    assert_eq!(offset.to_string(), "bl #4");
    assert_eq!(offset.operands[0].value, OperandValue::Immediate(0x1004));
    assert_eq!(offset.registers_written, [Register::LR]);
}
#[test]
fn iteration_stops_once_at_the_first_failure() {
    let engine = AArch64::default();
    let mut bytes = 0xd503201fu32.to_le_bytes().to_vec();
    bytes.extend_from_slice(&0xd65f03c0u32.to_le_bytes());
    bytes.extend_from_slice(&[0, 0]);
    let mut stream = engine.instructions(&bytes, u64::MAX - 3);
    let nop = stream.next().unwrap().unwrap();
    assert_eq!(
        (nop.address, nop.size(), nop.mnemonic()),
        (u64::MAX - 3, 4, "nop")
    );
    let ret = stream.next().unwrap().unwrap();
    assert_eq!((ret.address, ret.id), (0, InstructionId::RET));
    assert_eq!(ret.registers_read, [Register::LR]);
    assert_eq!(
        stream.next().unwrap().unwrap_err(),
        DecodeError::Truncated {
            address: 4,
            needed: 4,
            available: 2
        }
    );
    assert!(stream.next().is_none() && stream.next().is_none());
    assert!(engine.instructions(&[], 0).next().is_none());
    for len in 0..4 {
        assert_eq!(
            engine.decode_one(&[0; 3][..len], 17).unwrap_err(),
            DecodeError::Truncated {
                address: 17,
                needed: 4,
                available: len
            }
        );
    }
    let mut stream = engine.instructions(&[0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0], 42);
    assert_eq!(
        stream.next().unwrap().unwrap_err(),
        DecodeError::Invalid { address: 42 }
    );
    assert!(stream.next().is_none());
}
#[test]
fn endianness_only_changes_the_word_read() {
    let engine = AArch64 {
        endian: Endian::Big,
        ..Default::default()
    };
    let ret = engine
        .decode_one(&0xd65f03c0u32.to_be_bytes(), 0x80)
        .unwrap();
    assert_eq!(ret.to_string(), "ret");
    assert_eq!(ret.alias_id, Some(InstructionId::ALIAS_RET));
}
