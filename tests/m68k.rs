use opstone::{
    m68k::{Cpu, M68k, Register, Value},
    Backend, DecodeError,
};
#[test]
fn cpu_levels_and_short_extension_reads() {
    let old = M68k(Cpu::M68000);
    let new = M68k(Cpu::M68010);
    let code = [0x4e, 0x7a, 0x08, 0x01];
    assert_eq!(old.decode_one(&code, 0).unwrap().to_string(), "dc.w $4e7a");
    let i = new.decode_one(&code, 0).unwrap();
    assert_eq!(i.to_string(), "movec vbr, d0");
    assert_eq!(i.size, 4);
    assert_eq!(i.operands[1].value, Value::Register(Register(1)));
    let short = old.decode_one(&[0x4e, 0xb9, 0x12], 0).unwrap();
    assert_eq!(
        (short.size, short.to_string()),
        (3, "jsr $aaaaaaaa.l".into())
    );
    assert!(matches!(
        old.decode_one(&[0x4e], 0),
        Err(DecodeError::Truncated { needed: 2, .. })
    ));
}
#[test]
fn arithmetic_float_and_branch() {
    let cpu = M68k(Cpu::M68040);
    let bytes = [
        0xd4, 0x40, 0xf2, 0x3c, 0x44, 0x22, 0x40, 0x49, 0x0e, 0x56, 0x60, 0xfe,
    ];
    let i = cpu
        .instructions(&bytes, 0x1000)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(i[0].to_string(), "add.w d0, d2");
    assert_eq!(i[0].registers_read, [Register(1)]);
    assert_eq!(i[0].registers_written, [Register(3)]);
    assert_eq!(i[1].to_string(), "fadd.s #3.141500, fp0");
    assert_eq!(i[2].to_string(), "bra.b $100a");
    assert_eq!(
        i[2].operands[0].value,
        Value::Branch {
            displacement: -2,
            width: 1
        }
    );
}
