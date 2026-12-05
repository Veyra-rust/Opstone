use opstone::x86::{
    InstructionId as Id, Mode, OperandValue as V, Register as R,
    Syntax::{Att, Intel},
    X86,
};
use opstone::{Backend, DecodeError};

#[test]
fn real_mode_addresses_and_sequential_boundaries() {
    let x = X86::new(Mode::X16);
    let bytes = [0x8b, 0x42, 0xfc, 0xe9, 2, 0, 0x90, 0x90, 0x67, 0xe3, 0xfc];
    let records = x
        .instructions(&bytes, 0xfffb)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(records[0].address_size, 16);
    assert_eq!(records[0].to_string(), "mov ax, word ptr [bp + si - 4]");
    assert_eq!(records[1].target, Some(0x10003));
    assert_eq!(records[4].id, Id::JECXZ);
    assert_eq!(records[4].target, Some(0x10002));
    let mut offset = 0;
    for record in records {
        let sought = x
            .decode_one(&bytes[offset..], 0xfffb + offset as u64)
            .unwrap();
        assert_eq!(sought, record);
        offset += sought.size();
    }
    let full = [0x66, 0x67, 0x8b, 0x44, 0x88, 0xf0];
    let i = x.decode_one(&full, 0).unwrap();
    assert_eq!(i.to_string(), "mov eax, dword ptr [eax + ecx*4 - 0x10]");
    assert_eq!(i.address_size, 32);
    assert_eq!(i.encoding.prefix, [0, 0, 0x66, 0x67]);
    assert_eq!(
        (
            i.encoding.modrm_offset,
            i.encoding.disp_offset,
            i.encoding.disp_size
        ),
        (3, 5, 1)
    );
    assert_eq!(i.encoding.sib_index, Some(R::ECX));
    assert_eq!(i.encoding.sib_base, Some(R::EAX));
    assert_eq!(i.operands[0].width, 32);
    for end in 0..full.len() {
        assert!(matches!(
            x.decode_one(&full[..end], 123),
            Err(DecodeError::Truncated { address: 123, .. })
        ));
    }
    assert_eq!(
        x.decode_one(&[0x67, 0xa1, 0x78, 0x56, 0x34, 0x12], 0)
            .unwrap()
            .to_string(),
        "mov ax, word ptr [0x12345678]"
    );
    assert_eq!(
        x.decode_one(&[0xe3, 5], 0xffff_fffe).unwrap().target,
        Some(5)
    );
}

#[test]
fn att_layouts_preserve_explicit_and_implicit_operand_order() {
    let x = X86::new(Mode::X16);
    let load = x
        .decode_one(&[0x66, 0x67, 0x8b, 0x44, 0x88, 0xf0], 0)
        .unwrap();
    let view = load.display_with(Att);
    assert_eq!(view.mnemonic(), "movl");
    let mut operands = String::new();
    view.write_operands(&mut operands).unwrap();
    assert_eq!(operands, "-0x10(%eax, %ecx, 4), %eax");
    assert_eq!(view.operands(), [load.operands[1], load.operands[0]]);
    assert_eq!(load.display_with(Intel).to_string(), load.to_string());
    let near = x.decode_one(&[0xff, 0xd0], 0).unwrap();
    assert_eq!(near.display_with(Att).to_string(), "callw *%ax");
    let far = x.decode_one(&[0x9a, 2, 0, 3, 0], 0).unwrap();
    assert_eq!(far.display_with(Att).to_string(), "lcallw $0x3, $0x2");
    assert_eq!(far.display_with(Att).operands(), far.operands);
    let shift = x.decode_one(&[0xd1, 0x10], 0).unwrap();
    assert_eq!(shift.display_with(Att).to_string(), "rclw (%bx, %si)");
    assert_eq!(shift.display_with(Att).operands()[0].value, V::Immediate(1));
    assert_eq!(shift.display_with(Att).operands()[0].width, 16);
    assert_eq!(
        x.decode_one(&[0xf3, 0x66, 0xa5], 0)
            .unwrap()
            .display_with(Att)
            .to_string(),
        "rep movsl (%si), %es:(%di)"
    );
    for (mode, name) in [(Mode::X32, "calll"), (Mode::X64, "callq")] {
        let x = X86::new(mode);
        let call = x.decode_one(&[0xe8, 1, 0, 0, 0], 0xfffe).unwrap();
        assert_eq!(call.display_with(Att).mnemonic(), name);
        assert_eq!(call.target, Some(0x10004));
    }
}

#[test]
fn att_mask_access_is_distinct_from_intel_access() {
    let x = X86::new(Mode::X64);
    let i = x
        .decode_one(&[0x62, 0xf1, 0x6c, 0xd9, 0x58, 0x08], 0x1000)
        .unwrap();
    let a = i.display_with(Att);
    assert_eq!(
        a.to_string(),
        "vaddps (%rax){1to16}, %zmm2, %zmm1 {%k1} {z}"
    );
    let att = a.operands();
    assert_eq!(att.last().unwrap().value, V::Register(R::K1));
    assert_eq!(att.last().unwrap().access.0, 0);
    assert!(att.last().unwrap().zero_masking);
    assert!(i.registers_read.contains(&R::K1));
    assert!(!a.registers_access().0.contains(&R::K1));
}
