use opstone::{
    tricore::{InstructionId, OperandValue, Profile, Register, TriCore},
    Backend, DecodeError,
};

#[test]
fn mixed_width_memory_and_absolute_branch_targets() {
    let decoder = TriCore(Profile::Tc162);
    let code = [0xc6, 0x10, 0x09, 0xff, 0x08, 0x29, 0x6d, 0, 0x43, 4];
    let decoded = decoder
        .instructions(&code, 0x1000)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        decoded
            .iter()
            .map(|i| (i.address, i.size))
            .collect::<Vec<_>>(),
        [(0x1000, 2), (0x1002, 4), (0x1006, 4)]
    );
    assert_eq!(decoded[0].to_string(), "xor d0, d1");
    assert_eq!(decoded[1].to_string(), "ld.w d15, [a15]#0x88");
    assert_eq!(
        decoded[1].operands[1].value,
        OperandValue::Memory {
            base: Register(20),
            displacement: 0x88
        }
    );
    assert_eq!(decoded[2].to_string(), "call #0x188c");
    assert_eq!(
        decoded[2].operands[0].value,
        OperandValue::Immediate(0x188c)
    );
    assert_eq!(decoded[2].id.name(), Some("call"));
}
#[test]
fn profile_precedence_and_bounded_reads() {
    let old = TriCore(Profile::Tc110);
    let new = TriCore(Profile::Tc162);
    assert_eq!(new.decode_one(&[0x46, 0], 0).unwrap().to_string(), "not d0");
    assert_ne!(
        old.decode_one(&[0x46, 0], 0)
            .map(|r| r.to_string())
            .as_deref(),
        Ok("not d0")
    );
    for (data, required) in [(&[][..], 2), (&[0x46], 2), (&[0x6d, 0, 0], 4)] {
        assert_eq!(
            old.decode_one(data, 9).unwrap_err(),
            DecodeError::Truncated {
                address: 9,
                needed: required,
                available: data.len()
            }
        );
    }
    assert!(InstructionId(u16::MAX).name().is_none());
    assert!(Register(u8::MAX).name().is_none());
}
