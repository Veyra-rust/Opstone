//! Noncanonical encodings selected and rejected by the pinned operand decoders.
use opstone::arm::{Arm, InstructionId as Id, Mode, OperandValue, Register as R};
use opstone::{Access, Backend, DecodeError, Endian, Flow};

fn arm(word: u32) -> opstone::arm::Instruction {
    Arm::new(Mode::Arm, Endian::Little)
        .decode_one(&word.to_le_bytes(), 0x1000)
        .unwrap()
}

fn thumb(word: u32) -> opstone::arm::Instruction {
    Arm::new(Mode::Thumb, Endian::Big)
        .decode_one(&word.to_be_bytes(), 0x1000)
        .unwrap()
}

#[test]
fn compare_and_register_offsets_discard_reserved_fields() {
    let cmp = arm(0xe153_a213);
    assert_eq!(cmp.id, Id::CMP);
    assert_eq!(cmp.to_string(), "cmp r3, r3, lsl r2");
    assert_eq!(cmp.registers_read, [R::R3]);
    assert_eq!(cmp.registers_written, [R::CPSR]);
    let load = arm(0xe184_1ed2);
    assert_eq!(load.id, Id::LDRD);
    assert_eq!(load.to_string(), "ldrd r1, r2, [r4, r2]");
    assert_eq!(load.operands[2].access, Access::READ);
}

#[test]
fn bitfields_use_the_selected_operand_decoders_boundaries() {
    let insert = arm(0xe7c1_1392);
    assert_eq!(insert.to_string(), "bfi r1, r2, #1, #1");
    assert_eq!(insert.operands[0].access, Access::READ_WRITE);
    let extract = thumb(0xf7c2_712e);
    assert_eq!(extract.id, Id::UBFX);
    assert_eq!(extract.operands[2].value, OperandValue::Immediate(28));
    assert_eq!(extract.operands[3].value, OperandValue::Immediate(15));
    assert_eq!(thumb(0xea7f_afbf).to_string(), "mvns.w pc, pc, ror #10");
    assert_eq!(
        thumb(0xfa1c_fcee).to_string(),
        "uxtah r12, r12, lr, ror #16"
    );
}

#[test]
fn system_and_vfp_records_keep_size_signed_detail_and_printed_spelling() {
    for (call, text) in [
        (arm(0xe141_2374), "hvc #0x1234"),
        (thumb(0xf7e1_8234), "hvc.w #0x1234"),
    ] {
        assert_eq!(call.id, Id::HVC);
        assert_eq!(call.to_string(), text);
        assert_eq!((call.size, call.flow), (4, Flow::Call));
    }
    assert_eq!(arm(0xf10a_0acf).to_string(), "cpsie if, #0xf");
    let c = arm(0x3efb_da49);
    assert_eq!(c.operands[2].value, OperandValue::Immediate(-2));
    assert_eq!(c.to_string(), "vcvtlo.f32.u16 s27, s27, #4294967294");
    let s = thumb(0xeee1_babe);
    assert_eq!(s.to_string(), "vmsr fpscr, r11");
    assert!(s.registers_written.contains(&R::FPSCR));
}

#[test]
fn invalid_condition_allocation_and_coprocessor_fields_are_rejected() {
    for (mode, w) in [
        (Mode::Arm, 0x17ff_7df3_u32),
        (Mode::Arm, 0x7320_ffe6),
        (Mode::Thumb, 0xf68f_676e),
        (Mode::Thumb, 0xf387_8b1d),
        (Mode::Thumb, 0xb899_0000),
    ] {
        assert!(
            matches!(
                Arm::new(mode, Endian::Big).decode_one(&w.to_be_bytes(), 0x1000),
                Err(DecodeError::Invalid { .. })
            ),
            "{mode:?} {w:08x}"
        );
    }
    let push = arm(0x892d_61e2);
    assert!(push.registers_read.contains(&R::SP));
    assert!(push.registers_written.is_empty());
}
