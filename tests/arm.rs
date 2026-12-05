//! Scalar AArch32 and Thumb instruction and stream-state regressions.
use opstone::arm::{Arm, InstructionId as Id, Mode, OperandValue, Register as R};
use opstone::{Backend, DecodeError, Endian, Flow, StreamState};

#[test]
fn a32_condition_registers_and_explicit_rotation() {
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let rotated = arm.decode_one(&0xe2a87128u32.to_le_bytes(), 0).unwrap();
    assert_eq!(rotated.id, Id::ADC);
    assert_eq!(rotated.to_string(), "adc r7, r8, #40, #2");
    assert!(rotated.registers_read.contains(&R::CPSR));
    assert_eq!(rotated.operands[2].value, OperandValue::Immediate(40));
    let i = arm
        .decode_one(&0x20400001u32.to_le_bytes(), 0x7000)
        .unwrap();
    assert_eq!(i.to_string(), "subhs r0, r0, r1");
    assert_eq!(i.condition, Some(2));
    assert!(i.registers_read.contains(&R::R1));
    assert_eq!(i.registers_written, vec![R::R0]);
    assert!(!i.updates_flags);
}
#[test]
fn a32_exchange_wraps_and_stack_aliases_keep_canonical_ids() {
    let arm = Arm::new(Mode::Arm, Endian::Big);
    let blx = arm
        .decode_one(&0xfb000000u32.to_be_bytes(), 0xffff_fffc)
        .unwrap();
    assert_eq!(blx.target, Some(6));
    assert_eq!(blx.flow, Flow::Call);
    assert_eq!(blx.target_mode, Some(Mode::Thumb));
    assert!(blx.registers_written.contains(&R::LR));
    let pop = arm.decode_one(&0xe8bd8010u32.to_be_bytes(), 0).unwrap();
    assert_eq!(pop.id, Id::LDM);
    assert_eq!(pop.to_string(), "pop {r4, pc}");
    assert_eq!(pop.flow, Flow::Return);
    assert!(pop.registers_written.contains(&R::SP));
    assert!(pop.registers_written.contains(&R::PC));
    assert_eq!(pop.operands[0].value, OperandValue::RegisterList(0x8010));
    let ldr = arm.decode_one(&0xe4129000u32.to_be_bytes(), 0).unwrap();
    assert_eq!(ldr.to_string(), "ldr r9, [r2], #-0");
    assert!(ldr.writeback);
    assert!(
        matches!(ldr.operands[1].value,OperandValue::Memory(m) if m.base==R::R2 && m.post_index && m.displacement==0)
    );
}
#[test]
fn thumb_it_skips_failed_fetch_and_advances_by_instruction() {
    let thumb = Arm::new(Mode::Thumb, Endian::Little);
    let mut state = StreamState::default();
    assert_eq!(
        thumb
            .decode_next(&[0x0c, 0xbf], 0x1000, &mut state)
            .unwrap()
            .to_string(),
        "ite eq"
    );
    let saved = state;
    assert!(matches!(
        thumb.decode_next(&[0, 0xf1], 0x1002, &mut state),
        Err(DecodeError::Truncated {
            needed: 4,
            available: 2,
            ..
        })
    ));
    assert_eq!(state, saved);
    let wide = thumb
        .decode_next(&[0, 0xf1, 4, 0], 0x1002, &mut state)
        .unwrap();
    assert_eq!(wide.to_string(), "addeq.w r0, r0, #4");
    assert_eq!(wide.size, 4);
    let pred = thumb.decode_next(&[1, 0x38], 0x1006, &mut state).unwrap();
    assert_eq!(pred.to_string(), "subne r0, #1");
    assert!(!pred.updates_flags);
    assert_eq!(state, StreamState::default());
    assert!(thumb.decode_one(&[1, 0x38], 0x1006).unwrap().updates_flags);
}
#[test]
fn thumb_wide_endian_interworking_and_reserved_lists() {
    let thumb = Arm::new(Mode::Thumb, Endian::Big);
    let data = [0xf6, 0x4f, 0x60, 0xed, 0xf2, 0xc1, 0x20, 0x34, 0x47, 0x78];
    let insns = thumb
        .instructions(&data, 0x1002)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(insns[0].to_string(), "movw r0, #0xfeed");
    assert_eq!(insns[1].to_string(), "movt r0, #0x1234");
    assert_eq!(insns[2].target, Some(0x100c));
    assert_eq!(insns[2].target_mode, Some(Mode::Arm));
    let blx = thumb.decode_one(&[0xf7, 0xff, 0xef, 0xfe], 0x1002).unwrap();
    assert_eq!(blx.target, Some(0x1000));
    assert_eq!(blx.target_mode, Some(Mode::Arm));
    assert!(thumb.decode_one(&[0xe9, 0x27, 0xf7, 0x23], 0).is_err());
    assert!(Arm::new(Mode::Arm, Endian::Big)
        .decode_one(&[0xa1, 0x20, 0xb6, 0x7f], 0)
        .is_err());
}

#[test]
fn barriers_use_profile_names_and_preserve_the_raw_option() {
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let bytes = 0xf57ff059u32.to_le_bytes();
    let generic = arm.decode_one(&bytes, 0).unwrap();
    assert_eq!(generic.id, Id::DMB);
    assert_eq!(generic.to_string(), "dmb #0x9");
    assert_eq!(generic.barrier.unwrap().option, 9);
    let v8 = arm.with_v8(true).decode_one(&bytes, 0).unwrap();
    assert_eq!(v8.barrier.unwrap().name, Some("ishld"));
    assert_eq!(v8.to_string(), "dmb ishld");
    let mask = arm.decode_one(&0xe129f000u32.to_le_bytes(), 0).unwrap();
    assert_eq!(mask.to_string(), "msr cpsr_fc, r0");
    assert_eq!(
        mask.operands[0].value,
        OperandValue::StatusRegisterMask {
            register: R::CPSR,
            mask: 9
        }
    );
    assert!(mask.updates_flags);
}

#[test]
fn thumb_table_branches_and_preloads_preserve_indexed_addressing() {
    let thumb = Arm::new(Mode::Thumb, Endian::Little);
    let table = thumb.decode_one(&[0xd2, 0xe8, 0x10, 0xf0], 0x2002).unwrap();
    assert_eq!(table.to_string(), "tbh [r2, r0, lsl #1]");
    assert_eq!(table.flow, Flow::Jump);
    assert_eq!(table.target, None);
    assert_eq!(table.registers_read, vec![R::R2, R::R0]);
    let preload = thumb.decode_one(&[0x15, 0xf8, 0x04, 0xfc], 0).unwrap();
    assert_eq!(preload.id, Id::PLD);
    assert_eq!(preload.to_string(), "pld [r5, #-4]");
    assert_eq!(preload.operands.len(), 1);
    assert_eq!(preload.registers_read, vec![R::R5]);
}
