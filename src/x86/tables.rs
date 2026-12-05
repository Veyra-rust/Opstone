//! Readers for the deterministic little-endian tables from gen_x86_operands.py.
use super::{Flow, InstructionId, Mode, Register};

include!("data/schema.rs");
const RECORDS: &[u8] = include_bytes!("data/records.bin");
const RECIPES: &[u8] = include_bytes!("data/recipes.bin");
const LAYOUTS: &[u8] = include_bytes!("data/layouts.bin");
const STRINGS: &[u8] = include_bytes!("data/strings.bin");
const OFFSETS: &[u8] = include_bytes!("data/layout_offsets.bin");
const IMPLICIT: &[u8] = include_bytes!("data/implicit.bin");
const IMPLICIT_OFFSETS: &[u8] = include_bytes!("data/implicit_offsets.bin");

fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn u32_at(b: &[u8], i: usize) -> usize {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize
}

pub(super) fn string(i: usize) -> &'static str {
    let bytes = &STRINGS[i..];
    let len = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    std::str::from_utf8(&bytes[..len]).expect("generated ASCII string")
}
pub(super) struct Record {
    pub id: InstructionId,
    pub recipe: &'static [u8],
    pub layout: Layout,
    pub att: Layout,
    pub read: &'static [u8],
    pub write: &'static [u8],
    pub access: u16,
    pub imm_bits: u16,
    pub flow: Flow,
    pub flags: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Layout(pub &'static [u8]);
impl Layout {
    pub fn mnemonic(self) -> &'static str {
        string(u32_at(self.0, 0))
    }
    pub fn ops(self) -> impl Iterator<Item = (u8, u16)> {
        self.0[5..5 + 3 * usize::from(self.0[4])]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|b| (b[0], u16_at(b, 1)))
    }
}
pub(super) fn immediate_width(uid: u16) -> u16 {
    u16::from(RECORDS[usize::from(uid) * 12 + 10]) * 8
}
pub(super) fn record(uid: u16) -> Record {
    let r = &RECORDS[usize::from(uid) * 12..];
    let recipe = usize::from(u16_at(r, 2)) * 12;
    let read_layout = |idx| {
        let off = u32_at(OFFSETS, usize::from(idx) * 4);
        Layout(&LAYOUTS[off..off + 5 + usize::from(LAYOUTS[off + 4]) * 3])
    };
    let imp = &IMPLICIT[usize::from(u16_at(IMPLICIT_OFFSETS, usize::from(u16_at(r, 6)) * 2))..];
    let read_end = 2 + usize::from(imp[0]) * 2;
    let flags_at = usize::from(include_bytes!("data/flag_indices.bin")[usize::from(uid)]) * 8;
    let flags = u64::from_le_bytes(
        include_bytes!("data/flag_masks.bin")[flags_at..flags_at + 8]
            .try_into()
            .expect("generated flag mask"),
    );
    Record {
        flags,
        id: InstructionId(u16_at(r, 0)),
        recipe: &RECIPES[recipe..recipe + 12],
        layout: read_layout(u16_at(r, 4)),
        att: read_layout(u16_at(
            include_bytes!("data/att_layouts.bin"),
            usize::from(uid) * 2,
        )),
        read: &imp[2..read_end],
        write: &imp[read_end..read_end + usize::from(imp[1]) * 2],
        access: u16_at(r, 8),
        imm_bits: immediate_width(uid),
        flow: match r[11] {
            1 => Flow::Jump,
            2 => Flow::Conditional,
            3 => Flow::Call,
            4 => Flow::Return,
            5 => Flow::Stop,
            _ => Flow::Next,
        },
    }
}
pub(super) fn width(reg: Register, mode: Mode) -> u16 {
    let table = match mode {
        Mode::X16 | Mode::X32 => include_bytes!("data/regwidth32.bin"),
        Mode::X64 => include_bytes!("data/regwidth64.bin"),
    };
    u16::from(table[usize::from(reg.0)]) * 8
}

pub(super) fn alternate(uid: u16) -> u16 {
    u16_at(include_bytes!("data/alternate.bin"), usize::from(uid) * 2)
}
