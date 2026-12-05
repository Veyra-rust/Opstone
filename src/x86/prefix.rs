//! Render Intel prefixes after opcode selection. Mandatory SIMD prefixes are
//! part of the opcode and generally have no separate spelling.
use super::{encoding::Encoding, push_reg, Instruction, InstructionId as Id, Mode, Register as R};
use std::borrow::Cow;

pub(super) fn apply(ins: &mut Instruction, e: &Encoding, id: Id) {
    if ins.mode != Mode::X64
        && matches!(
            id,
            Id::LODSB
                | Id::LODSD
                | Id::LODSW
                | Id::CMPSB
                | Id::CMPSD
                | Id::CMPSW
                | Id::MOVSB
                | Id::MOVSW
                | Id::MOVSD
                | Id::OUTSB
                | Id::OUTSW
                | Id::OUTSD
        )
    {
        // Capstone assigns this implicit read by public instruction ID.
        push_reg(&mut ins.registers_read, R::DS);
    }
    let string = e.map == 0 && matches!(e.opcode, 0x6c..=0x6f | 0xa4..=0xa7 | 0xaa..=0xaf);
    let compare = string && matches!(e.opcode, 0xa6 | 0xa7 | 0xae | 0xaf);
    let transactional = e.repeat != 0
        && (e.lock
            || (e.map == 0
                && (matches!(e.opcode,0x86..=0x87|0x91..=0x97)
                    || e.repeat == 0xf3 && matches!(e.opcode,0x88..=0x89 | 0xc6..=0xc7))));
    let transactional = if e.stable {
        e.stable_xacquire != 0
            && (e.lock
                || id == Id::XCHG
                    && ins
                        .operands
                        .iter()
                        .any(|op| matches!(op.value, super::OperandValue::Memory(_))))
    } else {
        transactional
    };
    // With a final LOCK prefix the release prints the saved transactional hint.
    // With a final REP prefix on memory XCHG it prints the most recent REP byte.
    let repeat_byte = if e.stable && transactional && e.lock {
        e.stable_xacquire
    } else {
        e.repeat
    };
    let repeat = match repeat_byte {
        0xf2 if transactional => "xacquire ",
        0xf3 if transactional => "xrelease ",
        0xf2 if string && !(e.stable && id == Id::MOVSD) => "repne ",
        0xf3 if compare => "repe ",
        0xf3 if string => "rep ",
        0xf3 if id == Id::RET => "repz ",
        0xf2 if matches!(
            id,
            Id::CALL
                | Id::RET
                | Id::RETF
                | Id::RETFQ
                | Id::JMP
                | Id::JAE
                | Id::JA
                | Id::JBE
                | Id::JB
                | Id::JCXZ
                | Id::JECXZ
                | Id::JE
                | Id::JGE
                | Id::JG
                | Id::JLE
                | Id::JL
                | Id::JNE
                | Id::JNO
                | Id::JNP
                | Id::JNS
                | Id::JO
                | Id::JP
                | Id::JRCXZ
                | Id::JS
        ) =>
        {
            "bnd "
        }
        _ => "",
    };
    if string && !repeat.is_empty() {
        let count = match ins.mode {
            Mode::X16 => R::CX,
            Mode::X32 => R::ECX,
            Mode::X64 => R::RCX,
        };
        push_reg(&mut ins.registers_read, count);
        push_reg(&mut ins.registers_written, count);
    }
    ins.encoding.prefix[0] = if e.lock {
        0xf0
    } else if !repeat.is_empty() {
        e.repeat
    } else {
        0
    };
    let lock = if e.lock { "lock " } else { "" };
    let notrack = if e.ds_prefix && matches!(id, Id::CALL | Id::JMP) {
        "notrack "
    } else {
        ""
    };
    if !(repeat.is_empty() && lock.is_empty() && notrack.is_empty()) {
        ins.name = Cow::Owned(format!("{repeat}{lock}{notrack}{}", ins.name));
    }
}
