//! Operand-level regressions for scalar DSP and M-profile arithmetic.
use opstone::arm::{
    Arm, InstructionId as Id, Mode, OperandValue, Register as R, Shift, ShiftAmount, ShiftKind,
    SystemRegister,
};
use opstone::{Access, Backend, Endian};

fn mclass() -> Arm {
    Arm::new(Mode::Thumb, Endian::Little)
        .with_mclass(true)
        .with_v8(true)
}

#[test]
fn predicate_and_scale_select_overlapping_mve_encodings() {
    let cpu = mclass();
    let cmp = cpu.decode_one(&[0x31, 0xfe, 0x08, 0x0f], 0).unwrap();
    assert_eq!(cmp.to_string(), "vcmp.f16 eq, q0, q4");
    assert_eq!((cmp.id, cmp.condition), (Id::VCMP, Some(0)));
    assert!(cmp.registers_read.contains(&R::CPSR));
    assert!(cmp.registers_written.is_empty());
    let select = cpu.decode_one(&[0x31, 0xfe, 0x09, 0x0f], 0).unwrap();
    assert_eq!(select.id, Id::VPSEL);

    let convert = cpu.decode_one(&[0xbf, 0xef, 0x5e, 0x2c], 0).unwrap();
    assert_eq!(convert.to_string(), "vcvt.f16.s16 q1, q7, #1");
    assert_eq!(convert.operands[0].access, Access::READ_WRITE);
    let neon = cpu.decode_one(&[0xe0, 0xef, 0x5e, 0x2c], 0).unwrap();
    assert_eq!(neon.to_string(), "vcvt.f16.s16 q9, q7, #0x20");
    assert_eq!(neon.operands[0].access, Access::WRITE);
    assert_eq!(neon.operands[2].value, OperandValue::Immediate(32));

    let it = cpu.decode_one(&[0x1c, 0xbf], 0).unwrap();
    assert_eq!(
        (it.to_string().as_str(), it.predicate_mask),
        ("itt ne", Some(3))
    );
}

#[test]
fn rotations_reductions_and_widening_keep_public_identity() {
    let cpu = mclass();
    let cmp = cpu.decode_one(&[0x82, 0xfc, 0x4e, 0x68], 0).unwrap();
    assert_eq!(cmp.to_string(), "vcadd.f16 q3, q1, q7, #90");
    assert_eq!(cmp.operands[3].value, OperandValue::Immediate(90));
    let r = cpu.decode_one(&[0x88, 0xee, 0x02, 0xee], 0).unwrap();
    assert_eq!(r.to_string(), "vmlalv.s16 lr, r1, q4, q1");
    assert_eq!(r.id, Id::VMLALDAV);
    assert_eq!(r.operands[1].value, OperandValue::Register(R::R1));
    assert!(r.registers_written.contains(&R::LR));
    let sh = cpu.decode_one(&[0x31, 0xee, 0x0b, 0x3e], 0).unwrap();
    assert_eq!(sh.to_string(), "vshllt.s8 q1, q5, #8");
    assert!(sh.writeback);
    assert_eq!(sh.operands[2].value, OperandValue::Immediate(8));
}

#[test]
fn lane_transfers_and_duplication_have_typed_lanes_and_step() {
    let cpu = mclass();
    let lane = cpu.decode_one(&[0x79, 0xee, 0x30, 0x0b], 0).unwrap();
    assert_eq!(lane.to_string(), "vmov.s8 r0, q4[0xd]");
    assert_eq!(
        lane.operands[1].value,
        OperandValue::VectorElement {
            reg: R::Q4,
            lane: 13
        }
    );
    let pair = cpu.decode_one(&[0x11, 0xec, 0x14, 0x6f], 0).unwrap();
    assert_eq!(pair.to_string(), "vmov q3[3], q3[1], r4, r1");
    assert_eq!(pair.operands[1].access, Access::READ_WRITE);
    assert_eq!(pair.registers_written, [R::Q3]);
    let dup = cpu.decode_one(&[0x1b, 0xee, 0xe1, 0x2f], 0).unwrap();
    assert_eq!(dup.to_string(), "viwdup.u16 q1, r10, r1, #8");
    assert_eq!(dup.operands[1].access, Access::READ_WRITE);
    assert_eq!(dup.operands[3].value, OperandValue::Immediate(8));
}

#[test]
fn status_registers_preserve_numeric_selectors_and_masks() {
    let cpu = mclass();
    for (bytes, operand, encoding, sysm, mask, name) in [
        ([0xef, 0xf3, 0x02, 0x80], 1, 0x802, 2, 2, Some("eapsr")),
        ([0xef, 0xf3, 0xff, 0x80], 1, 0xff, 255, 15, None),
        (
            [0x80, 0xf3, 0x02, 0x8c],
            0,
            0xc02,
            0xc02,
            2,
            Some("eapsr_nzcvqg"),
        ),
    ] {
        let i = cpu.decode_one(&bytes, 0).unwrap();
        assert_eq!(
            i.operands[operand].value,
            OperandValue::SystemRegister(SystemRegister {
                encoding,
                banked: false,
                sysm,
                mask,
                name
            })
        );
    }
    let arm = Arm::new(Mode::Arm, Endian::Little);
    let banked = arm.decode_one(&[0, 2, 5, 0xe1], 0).unwrap();
    assert_eq!(banked.to_string(), "mrs r0, sp_usr");
    assert!(
        matches!(banked.operands[1].value, OperandValue::SystemRegister(s) if s.banked && s.mask == 255 && s.encoding == 5)
    );
}

#[test]
fn both_dsp_encodings_agree_on_shift_and_access() {
    for (mode, bytes) in [
        (Mode::Arm, [0xd3, 0x2f, 0x82, 0xe6]),
        (Mode::Thumb, [0xc2, 0xea, 0xe3, 0x72]),
    ] {
        let i = Arm::new(mode, Endian::Little)
            .decode_one(&bytes, 0x1000)
            .unwrap();
        assert_eq!(i.to_string(), "pkhtb r2, r2, r3, asr #0x1f");
        assert_eq!(
            i.operands[2].shift,
            Some(Shift {
                kind: ShiftKind::Asr,
                amount: ShiftAmount::Immediate(31)
            })
        );
        assert_eq!(i.registers_read, [R::R2, R::R3]);
        assert_eq!(i.registers_written, [R::R2]);
    }
    let arm = Arm::new(Mode::Arm, Endian::Little).with_v8(true);
    let crc = arm.decode_one(&[0x42, 0, 1, 0xe1], 0).unwrap();
    assert_eq!(crc.id, Id::CRC32B);
    assert_eq!(crc.registers_read, [R::R1, R::R2]);
}
