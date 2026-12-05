//! Security gateway and test-target instructions in the Thumb-2 system space.
use super::*;

pub(super) fn decode(c: Ctx, word: u32) -> Option<Instruction> {
    if word == 0xe97f_e97f {
        return Some(c.instruction(Id::SG, "sg", vec![]));
    }
    // Bits 5:0 are architecturally reserved. The pinned decoder accepts their
    // nonzero values as soft failures with the same instruction record.
    if word & 0xfff0_f000 != 0xe840_f000 {
        return None;
    }
    let id = [Id::TT, Id::TTT, Id::TTA, Id::TTAT][(word >> 6 & 3) as usize];
    Some(c.instruction(
        id,
        id.name()?,
        vec![reg(word >> 8 & 15, WR), reg(word >> 16 & 15, RD)],
    ))
}
