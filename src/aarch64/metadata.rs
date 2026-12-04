pub(super) struct Meta {
    pub id: u16,
    pub read: &'static [u16],
    pub write: &'static [u16],
    pub mem: u8,
    pub ops: &'static [(u8, u8)],
}
include!("data/metadata.inc.rs");
pub(super) fn opcode(index: u16) -> (&'static str, &'static Meta) {
    let (name, meta) = OPCODES[usize::from(index)];
    (name, &METADATA[usize::from(meta)])
}
pub(super) fn alias_id(name: &str) -> u16 {
    ALIAS_IDS
        .binary_search_by_key(&name, |r| r.0)
        .map(|i| ALIAS_IDS[i].1)
        .unwrap_or(0)
}
pub(super) fn sys_alias(encoding: u16) -> Option<(&'static str, &'static str, i64, bool)> {
    let &(_, mnemonic, name, id, needs_reg) =
        SYS_ALIASES.get(SYS_ALIASES.binary_search_by_key(&encoding, |r| r.0).ok()?)?;
    Some((mnemonic, name, id, needs_reg))
}
