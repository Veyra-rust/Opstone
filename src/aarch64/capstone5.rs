//! The released ARM64 encoding tables include distinct reserved-bit and feature rules.
#[path = "capstone5/names.rs"]
mod names;
pub(super) fn opcode(word: u32) -> Option<(u16, &'static str)> {
    let visit = |table: &[u8]| {
        crate::tablegen::traverse(
            table,
            word,
            |_| true,
            |op, _, soft| {
                let name = names::NAMES[usize::from(op)];
                if matches!(name, "MSRpstateImm1" | "MSRpstateImm4") {
                    let field = (word >> 13 & 56) | (word >> 5 & 7);
                    let crm = word >> 8 & 15;
                    if !matches!(field, 3 | 4 | 5 | 25 | 26 | 28 | 30 | 31)
                        || matches!(field, 3 | 4) && crm > 1
                    {
                        return None;
                    }
                }
                if name == "MSRpstatesvcrImm1" && !(1..=3).contains(&(word >> 9 & 7)) {
                    return None;
                }
                Some(((op, name), soft))
            },
        )
    };
    let (name, soft) = visit(include_bytes!("capstone5/32.bin"))
        .or_else(|| visit(include_bytes!("capstone5/Fallback32.bin")))?;
    (!soft).then_some(name)
}
