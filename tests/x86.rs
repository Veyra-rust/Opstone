use opstone::x86::{InstructionId as Id, Mode, OperandValue as V, Register as R, X86};
use opstone::{Backend, DecodeError, Flow};

#[test]
fn prologue_and_branch_stream() {
    let bytes = [0x55, 0x48, 0x89, 0xe5, 0x48, 0x83, 0xec, 0x20, 0x75, 0xf6];
    let backend = X86::new(Mode::X64);
    let records: Vec<_> = backend
        .instructions(&bytes, 0x4000)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        records.iter().map(|i| i.id).collect::<Vec<_>>(),
        [Id::PUSH, Id::MOV, Id::SUB, Id::JNE]
    );
    assert_eq!(records[0].registers_read, [R::RSP, R::RBP]);
    assert_eq!(records[1].operands[0].value, V::Register(R::RBP));
    assert_eq!(records[2].operands[1].width, 64);
    assert!(records[2].updates_flags);
    assert_eq!(
        (records[3].flow, records[3].target),
        (Flow::Conditional, Some(0x4000))
    );
}

#[test]
fn addressing_and_partial_buffers() {
    let x = X86::new(Mode::X64);
    // mov r9, [r12 + rcx*4 - 16]
    let bytes = [0x4d, 0x8b, 0x4c, 0x8c, 0xf0];
    let i = x.decode_one(&bytes, 0).unwrap();
    assert_eq!(i.to_string(), "mov r9, qword ptr [r12 + rcx*4 - 0x10]");
    let V::Memory(m) = i.operands[1].value else {
        panic!("expected memory")
    };
    assert_eq!(
        (m.base, m.index, m.scale, m.displacement),
        (Some(R::R12), Some(R::RCX), 4, -16)
    );
    for n in 0..bytes.len() {
        assert!(matches!(
            x.decode_one(&bytes[..n], 0x100),
            Err(DecodeError::Truncated { address: 0x100, .. })
        ));
    }
    let rip = x
        .decode_one(&[0x48, 0x8d, 0x05, 0xf0, 0xff, 0xff, 0xff], 0x401000)
        .unwrap();
    assert_eq!(rip.to_string(), "lea rax, [rip - 0x10]");
    assert_eq!(rip.target, None);
    let x32 = X86::new(Mode::X32);
    assert_eq!(
        x32.decode_one(&[0x67, 0x8b, 0x42, 0xfc], 0)
            .unwrap()
            .to_string(),
        "mov eax, dword ptr [bp + si - 4]"
    );
}

#[test]
fn prefixes_vector_and_invalid_forms() {
    let x = X86::new(Mode::X64);
    let text = |bytes: &[u8]| x.decode_one(bytes, 0).unwrap().to_string();
    assert_eq!(text(&[0x88, 0xe0]), "mov al, ah");
    assert_eq!(text(&[0x40, 0x88, 0xe0]), "mov al, spl");
    assert_eq!(text(&[0xf3, 0x0f, 0x1e, 0xfa]), "endbr64");
    assert_eq!(text(&[0xc5, 0xf8, 0x58, 0xc1]), "vaddps xmm0, xmm0, xmm1");
    assert_eq!(
        text(&[0x62, 0xf1, 0x7c, 0x48, 0x58, 0xc1]),
        "vaddps zmm0, zmm0, zmm1"
    );
    assert_eq!(text(&[0x0f, 0xc2, 0xc1, 4]), "cmpneqps xmm0, xmm1");
    assert_eq!(text(&[0x0f, 0xc2, 0xc1, 0xff]), "cmpps xmm0, xmm1, 0xff");
    for bytes in [&[0x8e, 0xc8][..], &[0x66; 15], &[0xc5, 0xc0, 0x77]] {
        assert!(matches!(
            x.decode_one(bytes, 1),
            Err(DecodeError::Invalid { address: 1 })
        ));
    }
    assert!(matches!(
        x.decode_one(&[0xc5], 4),
        Err(DecodeError::Truncated { .. })
    ));
}

#[test]
fn evex_memory_broadcast_and_zeroing_keep_operand_order() {
    let x = X86::new(Mode::X64);
    let shuffle = x
        .decode_one(&[0x62, 0xf1, 0x7c, 0xd9, 0xc6, 0x00, 0x03], 0)
        .unwrap();
    assert_eq!(
        shuffle.to_string(),
        "vshufps zmm0 {k1} {z}, zmm0, dword ptr [rax]{1to16}, 3"
    );
    assert!(shuffle.operands[1].zero_masking);
    assert_eq!(shuffle.operands[1].value, V::Register(R::K1));
    assert!(matches!(shuffle.operands[3].value, V::Memory(_)));
    assert_eq!(shuffle.operands[3].broadcast, Some(16));
    assert_eq!(
        shuffle.operands.iter().filter(|op| op.zero_masking).count(),
        1
    );
    assert!(!shuffle.suppress_all_exceptions);
    assert_eq!(shuffle.rounding, None);

    // This writer path spells the broadcast but supplies no operand detail for it.
    let add = x
        .decode_one(&[0x62, 0xf1, 0x7c, 0xd9, 0x58, 0x00], 0)
        .unwrap();
    assert!(add.to_string().ends_with("dword ptr [rax]{1to16}"));
    assert_eq!(add.operands[3].broadcast, None);
}

#[test]
fn evex_embedded_rounding_and_sae_only() {
    use opstone::x86::RoundingMode::*;
    let x = X86::new(Mode::X64);
    for (bits, mode, suffix) in [
        (0x19, ToNearest, "{rn-sae}"),
        (0x39, Down, "{rd-sae}"),
        (0x59, Up, "{ru-sae}"),
        (0x79, TowardZero, "{rz-sae}"),
    ] {
        let add = x
            .decode_one(&[0x62, 0xf1, 0x7c, bits, 0x58, 0xc1], 0)
            .unwrap();
        assert!(add.suppress_all_exceptions);
        assert_eq!(add.rounding, Some(mode));
        assert!(add.to_string().ends_with(suffix));
    }
    let min = x
        .decode_one(&[0x62, 0xf1, 0x7c, 0x19, 0x5d, 0xc1], 0)
        .unwrap();
    assert!(min.suppress_all_exceptions);
    assert_eq!(min.rounding, None);
    assert!(min.to_string().ends_with("{sae}"));
}
