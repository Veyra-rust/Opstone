use opstone::{arm, Arm, Backend, Endian, Flow};

#[test]
fn a32_stack_aliases_keep_the_architectural_stack_update() {
    let arm = Arm::new(arm::Mode::Arm, Endian::Little);
    let sp = arm::Register::SP;
    for (word, mask, flow, access) in [
        (0xe92d_4800_u32, 0x4800, Flow::Next, opstone::Access::READ),
        (
            0xe8bd_8800_u32,
            0x8800,
            Flow::Return,
            opstone::Access::WRITE,
        ),
    ] {
        let insn = arm.decode_one(&word.to_le_bytes(), 0x1000).unwrap();
        assert!(insn.writeback);
        assert!(insn.registers_read.contains(&sp) && insn.registers_written.contains(&sp));
        assert_eq!(insn.flow, flow);
        assert_eq!(insn.operands.len(), 1);
        assert_eq!(
            insn.operands[0].value,
            arm::OperandValue::RegisterList(mask)
        );
        assert_eq!(insn.operands[0].access, access);
    }
}
