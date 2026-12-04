//! Match AArch64 address writeback and post-index detail to the reference printer.
use super::{
    access, ties, Access, Detail, Layout, Memory, Meta, Piece, Raw, RawOperand, Register, Value,
};

pub(super) fn finish(
    d: &mut Detail,
    raw: &Raw,
    _name: &str,
    meta: &Meta,
    layout: &Layout,
    unsigned: bool,
) {
    // Capstone checks for a signed displacement in its output stream. With
    // unsigned syntax a negative displacement is printed as a positive hex
    // value, so the check fails while the signed memory operand is retained.
    if unsigned
        && d.post_index
        && d.operands
            .iter()
            .any(|op| matches!(op.value, Value::Memory(m) if m.displacement < 0))
    {
        d.post_index = false;
    }
    // The reference's final memory-access correction visits slots after
    // operand zero. Slot zero keeps the mapped access (including tied writes).
    if let Some(op) = d.operands.first_mut() {
        if matches!(op.value, Value::Memory(_)) {
            op.access = access(meta, ties(raw.opcode), 0).1;
        }
    }
    if !matches!(
        layout.mnemonic,
        "ld1"
            | "ld2"
            | "ld3"
            | "ld4"
            | "ld1r"
            | "ld2r"
            | "ld3r"
            | "ld4r"
            | "st1"
            | "st2"
            | "st3"
            | "st4"
    ) {
        return;
    }
    if !layout.alias {
        if let Some(Piece::Imm { index, .. }) = layout.pieces.last() {
            // PostIncOperand(XZR) sets the memory displacement, then Capstone
            // increments the public operand count leaving one empty slot.
            if raw.operands.get(*index) == Some(&RawOperand::Reg(Register::XZR.0)) {
                d.push(Value::Invalid, Access(0));
            }
        }
        return;
    }
    // These aliases encode the fixed increment in the TableGen template. Their
    // last emitted register is the base, even though the normal mapping marks
    // the underlying operand as an explicit register.
    let Some(Piece::Literal(suffix)) = layout.pieces.last() else {
        return;
    };
    let Some(disp) = suffix
        .strip_prefix("], #")
        .and_then(|n| n.parse::<i64>().ok())
    else {
        return;
    };
    let Some(base_op) = d.operands.last_mut() else {
        return;
    };
    if let Value::Register(base) = base_op.value {
        base_op.value = Value::Memory(Memory {
            base: Some(base),
            index: None,
            displacement: disp,
        });
        base_op.access = Access(meta.mem);
        d.post_index = true;
    }
}
