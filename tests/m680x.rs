use opstone::m680x::{Cpu, InstructionId as Id, M680x, OperandValue as V, Register as R};
use opstone::{Access, Backend, DecodeError};

#[test]
fn cpu12_loop_and_transfer_ids_preserve_the_opcode_and_postbyte() {
    let cpu = M680x::new(Cpu::Cpu12);
    let i = cpu.decode_one(&[0x04, 0x75, 0x10], 0x1000).unwrap();
    assert_eq!(i.id, Id::DBEQ);
    assert_eq!(i.decoded_id, Id::TBNE);
    assert_eq!(i.to_string(), "tbne x, $0f13");
    assert_eq!(i.groups, [7, 1]);
    assert_eq!(i.operands[0].access, Access::READ_WRITE);
    assert_eq!(
        i.operands[1].value,
        V::Relative {
            offset: -240,
            address: 0x0f13
        }
    );
    let exg = cpu.decode_one(&[0xb7, 0x81], 0).unwrap();
    assert_eq!((exg.id, exg.decoded_id), (Id::TFR, Id::EXG));
    assert_eq!(exg.registers_written, [R::A, R::B]);
}

#[test]
fn indexed_and_hidden_registers_retain_structured_details() {
    let cpu = M680x::new(Cpu::Hd6309);
    let x = cpu.decode_one(&[0x30, 0x9f, 0x3b, 0x38], 0x1000).unwrap();
    assert_eq!(x.to_string(), "leax [$3b38]");
    assert_eq!(
        x.operands[1].value,
        V::Extended {
            address: 0x3b38,
            indirect: true
        }
    );
    assert_eq!(x.registers_read, [R::CC]);
    assert_eq!(x.registers_written, [R::CC, R::X]);
    let pc = cpu.decode_one(&[0xa6, 0x8c, 0xfe], 0x1000).unwrap();
    let V::Indexed(x) = pc.operands[1].value else {
        panic!("expected indexed operand")
    };
    assert_eq!((x.base, x.offset, x.offset_address), (R::PC, -2, 0x1003));
    let tfm = cpu.decode_one(&[0x11, 0x38, 1], 0x1000).unwrap();
    assert_eq!(tfm.to_string(), "tfm d+, x+");
    assert_eq!(tfm.registers_written, [R::W, R::D, R::X]);
    let mul = M680x::new(Cpu::M6805).decode_one(&[0x42], 0).unwrap();
    assert_eq!(mul.registers_read, [R::CC, R::A, R::X]);
}

#[test]
fn immediate_rendering_and_bounded_instruction_reads() {
    let cpu = M680x::new(Cpu::M6809);
    let i = cpu.decode_one(&[0x10, 0x8e, 0xff, 0xff], 0).unwrap();
    assert_eq!(i.to_string(), "ldy #-1");
    let mut text = String::new();
    i.write_operands(&mut text, true).unwrap();
    assert_eq!(text, "#65535");
    assert_eq!(i.operands[1].value, V::Immediate(-1));
    let i = cpu.decode_one(&[0x10, 0x8e, 0xff], 0).unwrap();
    assert_eq!((i.id, i.decoded_id, i.size), (Id::LDY, Id::ILLGL, 1));
    assert_eq!(i.to_string(), "fcb $10");
    let word = cpu.decode_one(&vec![0x42; 65536], 0x2000).unwrap();
    assert_eq!(word.to_string(), "fcb $00");
    let hc = M680x::new(Cpu::Cpu12);
    assert!(matches!(
        hc.decode_one(&[0xa6, 0xe2, 0], 0),
        Err(DecodeError::Truncated { needed: 4, .. })
    ));
    let stream: Vec<_> = cpu
        .instructions(&[0x20, 0xfe, 0x39], 0)
        .map(|i| i.unwrap().address)
        .collect();
    assert_eq!(stream, [0, 2]);
}
