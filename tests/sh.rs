use opstone::sh::{AddressMode, Cpu, DspOperandKind, InstructionId, Operand, Register, SuperH};
use opstone::{Backend, DecodeError, Endian};

#[test]
fn register_updates_and_wrapping_pc() {
    let sh = SuperH::new(Cpu::Sh4A, Endian::Little);
    let load = sh.decode_one(&[0x36, 0x64], 0x1000).unwrap();
    assert_eq!(load.data_width, 32);
    let Operand::Memory(memory) = load.operands[0] else {
        panic!("memory source")
    };
    assert_eq!(memory.mode, AddressMode::PostIncrement);
    assert_eq!(load.registers_written, [Register::R3, Register::R4]);
    assert_eq!(load.to_string(), "mov.l @r3+,r4");
    let branch = sh.decode_one(&[0xfe, 0xaf], u64::MAX - 1).unwrap();
    assert_eq!(branch.id, InstructionId::BRA);
    assert_eq!(branch.groups, [1, 7]);
    assert_eq!(branch.to_string(), "bra 0xfffffffe");
}

#[test]
fn float_and_extended_modes() {
    let integer = SuperH::new(Cpu::Sh4A, Endian::Little);
    assert!(matches!(
        integer.decode_one(&[0x0a, 0xf1], 0),
        Err(DecodeError::Invalid { .. })
    ));
    let float = integer.with_fpu(true).decode_one(&[0x0a, 0xf1], 0).unwrap();
    assert_eq!(float.id, InstructionId::FMOV);
    assert_eq!(float.registers_read, [Register::R1, Register::FR0]);
    let wide = SuperH::new(Cpu::Sh2A, Endian::Big);
    let data = [0x32, 0x11, 0x92, 0, 0x32, 0x49, 0x31, 0];
    let instructions: Vec<_> = wide
        .instructions(&data, 0xffff_fffe)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!((instructions[0].size, instructions[0].data_width), (4, 16));
    assert_eq!(instructions[0].to_string(), "movu.w @(1024,r1),r2");
    assert_eq!(instructions[1].to_string(), "bld.b #4,@(256,r2)");
    assert_eq!(instructions[1].address, 0x1_0000_0002);
    assert!(matches!(
        wide.decode_one(&data[..3], 4),
        Err(DecodeError::Truncated {
            needed: 4,
            available: 3,
            ..
        })
    ));
}

#[test]
fn dsp_packet_slots_and_priorities() {
    let dsp = SuperH::new(Cpu::Sh4A, Endian::Big)
        .with_dsp(true)
        .with_fpu(true);
    let both = dsp.decode_one(&[0xf8, 0, 0x60, 0xde], 0).unwrap();
    assert_eq!(both.id, InstructionId::DSP);
    assert_eq!(both.to_string(), "psub a1,y1,a0 pmuls x0,y0,a1");
    let Operand::Dsp(op) = both.operands[2] else {
        panic!("parallel ALU slot")
    };
    assert_eq!(op.opcode.name(), Some("psub_pmuls"));
    assert_eq!(
        op.registers,
        [
            Register::DSP_A1,
            Register::DSP_Y1,
            Register::DSP_A0,
            Register::DSP_X0,
            Register::DSP_Y0,
            Register::DSP_A1
        ]
    );
    let single = dsp.decode_one(&[0xf4, 3], 0).unwrap();
    let Operand::Dsp(op) = single.operands[0] else {
        panic!("single transfer slot")
    };
    assert_eq!(
        op.kinds,
        [DspOperandKind::Register, DspOperandKind::PreDecrement]
    );
    assert_eq!(op.width, 32);
    assert_eq!(
        dsp.decode_one(&[0xf0, 0], 0).unwrap().text(),
        ("nopx".into(), "nopy".into())
    );
    assert!(matches!(
        dsp.decode_one(&[0xf8, 0, 0], 0),
        Err(DecodeError::Truncated { needed: 4, .. })
    ));
    assert!(matches!(
        dsp.decode_one(&[0xfc, 0], 0),
        Err(DecodeError::Invalid { .. })
    ));
}

#[test]
fn reserved_wide_inputs_have_bounded_records() {
    let sh = SuperH::new(Cpu::Sh2A, Endian::Big).with_dsp(true);
    for first in [0x3211_u16, 0x3249] {
        for second in 0..=u16::MAX {
            let [a, b] = first.to_be_bytes();
            let [c, d] = second.to_be_bytes();
            if let Ok(i) = sh.decode_one(&[a, b, c, d], 0) {
                assert!(i.operands.len() <= 3);
            }
        }
    }
}
