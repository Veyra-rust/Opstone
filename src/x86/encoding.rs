//! Decode x86 prefix groups and select an internal opcode using Capstone's
//! generated LLVM decision tables. See NOTICE and licenses/LLVM-NCSA.txt.
use super::{Mode, Register};
use crate::DecodeError;

#[path = "lookup.rs"]
mod table;
const DATA: &[u8] = include_bytes!("lookup.bin");

const LONG: u16 = 1;
const F3: u16 = 1 << 1;
const F2: u16 = 1 << 2;
const REX_W: u16 = 1 << 3;
const OPSIZE: u16 = 1 << 4;
const ADSIZE: u16 = 1 << 5;
const VEX: u16 = 1 << 6;
const VEX_L: u16 = 1 << 7;
const EVEX: u16 = 1 << 8;
const EVEX_L: u16 = 1 << 9;
const EVEX_L2: u16 = 1 << 10;
const EVEX_K: u16 = 1 << 11;
const EVEX_Z: u16 = 1 << 12;
const EVEX_B: u16 = 1 << 13;

pub(super) struct Encoding {
    pub uid: u16,
    pub stable: bool,
    pub stable_xacquire: u8,
    pub prefix: [u8; 4],
    pub opcode_bytes: [u8; 4],
    pub map: u8,
    pub opcode: u8,
    /// Offset of the ModR/M byte or the first operand after the opcode.
    pub pos: usize,
    pub has_modrm: bool,
    pub rex: u8,
    pub reg_ext: u8,
    pub rm_ext: u8,
    pub index_ext: u8,
    pub base_ext: u8,
    pub vvvv: u8,
    pub mask: u8,
    pub rounding: u8,
    pub op_bits: u16,
    pub addr_bits: u16,
    pub segment: Option<Register>,
    pub ds_prefix: bool,
    pub lock: bool,
    pub repeat: u8,
    pub vector: bool,
    pub evex: bool,
}

struct Input<'a> {
    bytes: &'a [u8],
    address: u64,
    pos: usize,
}

impl Input<'_> {
    fn invalid(&self) -> DecodeError {
        DecodeError::Invalid {
            address: self.address,
        }
    }

    fn at(&self, pos: usize) -> Result<u8, DecodeError> {
        if pos >= 15 {
            return Err(self.invalid());
        }
        self.bytes.get(pos).copied().ok_or(DecodeError::Truncated {
            address: self.address,
            needed: pos + 1,
            available: self.bytes.len(),
        })
    }

    fn take(&mut self) -> Result<u8, DecodeError> {
        let byte = self.at(self.pos)?;
        self.pos += 1;
        Ok(byte)
    }
}

#[derive(Default)]
struct Prefixes {
    rex: u8,
    repeat: u8,
    mandatory: u8,
    lock: bool,
    op_size: bool,
    addr_size: bool,
    segment: Option<Register>,
    ds_prefix: bool,
    segment_byte: u8,
    vector: Option<Vector>,
}

struct Vector {
    attrs: u16,
    map: u8,
    vvvv: u8,
    reg_high: u8,
    rm_high: u8,
    mask: u8,
    rounding: u8,
    w: bool,
}

impl Prefixes {
    fn read<const STABLE: bool>(
        input: &mut Input<'_>,
        long: bool,
    ) -> Result<(Self, u8), DecodeError> {
        let mut p = Self::default();
        loop {
            let b = input.take()?;
            if STABLE {
                let next = input.bytes.get(input.pos).copied();
                let adjacent =
                    next.is_some_and(|n| n == 0x0f || long && (0x40..=0x4f).contains(&n));
                if (matches!(b, 0xf2 | 0xf3) && (adjacent || next == Some(0x66)))
                    || (b == 0x66 && p.mandatory == 0 && adjacent)
                {
                    p.mandatory = b;
                }
                if b == 0xf0 {
                    p.repeat = 0;
                }
                if matches!(b, 0xf2 | 0xf3) {
                    p.lock = false;
                }
            }
            match b {
                0xf0 => p.lock = true,
                0xf2 | 0xf3 => p.repeat = b,
                0x66 => p.op_size = true,
                0x67 => p.addr_size = true,
                0x26 | 0x2e | 0x36 | 0x3e | 0x64 | 0x65 => {
                    // In long mode only FS and GS affect addressing. Capstone
                    // keeps the first effective override if more follow.
                    if STABLE || !long || p.segment.is_none() {
                        p.ds_prefix = b == 0x3e;
                        p.segment_byte = b;
                    }
                    if STABLE || !long || (b >= 0x64 && p.segment.is_none()) {
                        p.segment = Some(match b {
                            0x26 => Register::ES,
                            0x2e => Register::CS,
                            0x36 => Register::SS,
                            0x3e => Register::DS,
                            0x64 => Register::FS,
                            _ => Register::GS,
                        });
                    }
                }
                0x40..=0x4f if long => {
                    p.rex = b;
                    continue;
                }
                _ => return Ok((p, b)),
            }
            // Only the REX immediately preceding the opcode is effective.
            p.rex = 0;
        }
    }

    fn read_vector<const STABLE: bool>(
        &mut self,
        b: u8,
        long: bool,
        input: &mut Input<'_>,
    ) -> Result<bool, DecodeError> {
        if !matches!(b, 0x62 | 0xc4 | 0xc5 | 0x8f) {
            return Ok(false);
        }
        let p0 = input.at(input.pos)?;
        let vector_form = long || p0 & 0xc0 == 0xc0;
        match b {
            0x8f if p0 & 0x38 == 0 => return Ok(false), // legacy POP
            0xc4 | 0xc5 if !vector_form => return Ok(false), // LES/LDS
            0x62 if !vector_form || p0 & 0x0c != 0 => return Ok(false), // BOUND
            0x62 if input.at(input.pos + 1)? & 4 == 0 => return Ok(false),
            _ => {}
        }
        input.pos += 1;
        let short = b == 0xc5;
        let evex = b == 0x62;
        let p1 = if short { p0 } else { input.take()? };
        let p2 = if evex { input.take()? } else { 0 };
        let map = match b {
            0xc5 => 1,
            0x62 => p0 & 3,
            0x8f => match p0 & 31 {
                8..=10 => (p0 & 31) - 4,
                _ => return Err(input.invalid()),
            },
            _ => p0 & 31,
        };
        if b != 0x8f && !(1..=3).contains(&map) {
            return Err(input.invalid());
        }
        let w = !short && p1 & 0x80 != 0;
        let ll = (p2 >> 5) & 3;
        let mask = p2 & 7;
        let mut attrs = [0, OPSIZE, F3, F2][usize::from(p1 & 3)];
        if evex {
            attrs |= EVEX;
            if ll & 1 != 0 {
                attrs |= EVEX_L;
            }
            if ll & 2 != 0 {
                attrs |= EVEX_L2;
            }
            if mask != 0 {
                attrs |= EVEX_K;
            }
            if p2 & 0x80 != 0 {
                attrs |= EVEX_Z;
            }
            if p2 & 0x10 != 0 {
                attrs |= EVEX_B;
            }
        } else {
            attrs |= VEX;
            if p1 & 4 != 0 {
                attrs |= VEX_L;
            }
            self.op_size |= (!STABLE || b != 0xc4) && p1 & 3 == 1;
        }
        if long {
            let r = (!p0 >> 5) & 4;
            let xb = if short { 0 } else { (!p0 >> 5) & 3 };
            self.rex = 0x40 | (u8::from(w) << 3) | r | xb;
        }
        let high = evex && long;
        self.vector = Some(Vector {
            attrs,
            map,
            w,
            mask,
            rounding: ll,
            vvvv: ((!p1 >> 3) & 15) | if high { (!p2 & 8) << 1 } else { 0 },
            reg_high: if high { !p0 & 16 } else { 0 },
            rm_high: if high { (!p0 & 64) >> 2 } else { 0 },
        });
        Ok(true)
    }
}

fn word(at: usize) -> u16 {
    u16::from_le_bytes([DATA[at], DATA[at + 1]])
}

fn decision<const STABLE: bool>(
    map: u8,
    attrs: u16,
    opcode: u8,
    input: &Input<'_>,
    force_reg: bool,
) -> Result<(u16, bool), DecodeError> {
    let context = usize::from(DATA[table::CONTEXT + usize::from(attrs)]);
    let row = usize::from(map) * table::CONTEXT_COUNT + context;
    let page = usize::from(word(table::PAGES + 2 * row));
    let entry = |opcode| table::DECISIONS + (page * 256 + usize::from(opcode)) * 3;
    let mut at = entry(opcode);
    let mut kind = DATA[at];
    let mut offset = 0;
    if kind != 0 {
        let mut m = input.at(input.pos)?;
        if force_reg {
            m |= 0xc0;
        }
        // Reserved x87 arithmetic encodings and AMD prefetch hints use
        // the operand layout of an existing instruction in the reference.
        if !STABLE {
            match (map, opcode) {
                (0, 0xdc) if m & 0xf0 == 0xd0 => at = entry(0xd8),
                (0, 0xdd | 0xdf) if m & 0xf8 == 0xc8 => at = entry(0xd9),
                (0, 0xde) if m & 0xf8 == 0xd0 => {
                    at = entry(0xd8);
                    m |= 8;
                }
                (1, 0x0d) if m < 0xc0 && m & 0x20 != 0 => m &= 0xc7,
                _ => {}
            }
        }
        kind = DATA[at];
        let reg = (m >> 3) & 7;
        offset = match (kind, m >= 0xc0) {
            (1, direct) => u8::from(direct),
            (2, true) => 8 + (m & 0x3f),
            (2, false) | (3, false) => reg,
            (3, true) => 8 + reg,
            _ => m,
        };
    }
    let start = usize::from(word(at + 1));
    Ok((
        word(table::UIDS + 2 * (start + usize::from(offset))),
        kind != 0,
    ))
}

// 3DNow! puts its opcode selector after the ModR/M, SIB and displacement.
fn trailing_opcode(input: &Input<'_>, addr_bits: u16) -> Result<u8, DecodeError> {
    let m = input.at(input.pos)?;
    let (mode, rm) = (m >> 6, m & 7);
    let mut end = input.pos + 1;
    if mode != 3 {
        let direct = if addr_bits == 16 {
            rm == 6
        } else if rm == 4 {
            let sib = input.at(end)?;
            end += 1;
            sib & 7 == 5
        } else {
            rm == 5
        };
        end += match mode {
            0 if !direct => 0,
            1 => 1,
            _ if addr_bits == 16 => 2,
            _ => 4,
        };
    }
    input.at(end)
}

fn legacy_attrs<const STABLE: bool>(p: &Prefixes, map: u8, op: u8, mode: Mode) -> u16 {
    if STABLE && map != 0 && p.mandatory != 0 {
        return match p.mandatory {
            0xf2 => F2,
            0xf3 => F3,
            0x66 if mode != Mode::X16 => OPSIZE,
            _ => 0,
        };
    }
    let mut attrs = if p.op_size && mode != Mode::X16 {
        OPSIZE
    } else {
        0
    } | if p.addr_size { ADSIZE } else { 0 };
    if map != 0 || op == 0x90 && p.repeat == 0xf3 {
        attrs |= match p.repeat {
            0xf2 => F2,
            0xf3 => F3,
            _ => 0,
        };
    }
    if STABLE {
        return attrs;
    }
    if map == 1 && matches!(op, 0xbc | 0xbd) {
        attrs &= !F2;
    }
    if attrs & OPSIZE != 0 && attrs & (F2 | F3) != 0 {
        attrs &= !match map {
            1 if matches!(op, 0xc0..=0xc1 | 0xc8..=0xcf | 0xb0..=0xb7 | 0x18..=0x1f | 0xff) => {
                F2 | F3
            }
            1 => match op >> 4 {
                1 | 5..=7 | 12..=15 => OPSIZE,
                0 | 2..=4 | 8..=10 => F2 | F3,
                _ => 0,
            },
            2 if op >= 0xf0 => OPSIZE,
            7 => OPSIZE,
            _ => 0,
        };
    }
    attrs
}

pub(super) fn identify<const STABLE: bool>(
    bytes: &[u8],
    address: u64,
    mode: Mode,
) -> Result<Encoding, DecodeError> {
    let mut input = Input {
        bytes,
        address,
        pos: 0,
    };
    let long = mode == Mode::X64;
    let (mut p, first) = Prefixes::read::<STABLE>(&mut input, long)?;
    let start = input.pos - 1;
    let prefix = [
        0,
        p.segment_byte,
        if p.op_size { 0x66 } else { 0 },
        if p.addr_size { 0x67 } else { 0 },
    ];
    // The 5.x decoder consumes REX and VEX/EVEX/XOP at the same prefix
    // position. A byte following REX is decoded as an ordinary opcode.
    let vector = (!STABLE || p.rex == 0) && p.read_vector::<STABLE>(first, long, &mut input)?;
    let addr_bits = match (mode, p.addr_size) {
        (Mode::X64, false) => 64,
        (Mode::X16, false) | (Mode::X32, true) => 16,
        _ => 32,
    };
    let prefix_end = input.pos;
    let (map, opcode) = if let Some(v) = &p.vector {
        (v.map, input.take()?)
    } else if first == 0x0f {
        match input.take()? {
            0x38 => (2, input.take()?),
            0x3a => (3, input.take()?),
            0x0f => (7, trailing_opcode(&input, addr_bits)?),
            b => (1, b),
        }
    } else {
        (0, first)
    };
    let mut attrs = p.vector.as_ref().map_or_else(
        || legacy_attrs::<STABLE>(&p, map, opcode, mode),
        |v| v.attrs,
    );
    if long {
        attrs |= LONG;
    }
    let rex_w = p.rex & 8 != 0;
    if rex_w {
        attrs = (attrs | REX_W) & !ADSIZE;
    }
    if mode == Mode::X16 && (map, opcode) == (0, 0xe3) {
        attrs ^= ADSIZE;
    }
    let rex_ret = !STABLE && long && rex_w && map == 0 && matches!(opcode, 0xc2 | 0xc3);
    if rex_ret {
        attrs &= !OPSIZE;
    }
    if long
        && p.op_size
        && ((map == 0 && matches!(opcode, 0xe8 | 0xe9))
            || (map == 1 && (0x82..=0x8f).contains(&opcode)))
    {
        attrs ^= OPSIZE;
    }
    let absolute = matches!((map, opcode), (0, 0xa0..=0xa3) | (1, 0xae) | (2, 0xf8));
    if absolute {
        if p.addr_size {
            attrs |= ADSIZE;
        }
        if p.op_size {
            attrs |= OPSIZE;
        }
        if mode == Mode::X16 {
            attrs ^= ADSIZE;
            if map == 0 {
                attrs ^= OPSIZE;
            }
        }
    }
    let force_reg = !vector && map == 1 && (0x20..=0x23).contains(&opcode);
    let select = |attrs, op| decision::<STABLE>(map, attrs, op, &input, force_reg);
    let (mut uid, mut has_modrm) = select(attrs, opcode)?;
    if !long && p.vector.as_ref().is_some_and(|v| v.w) {
        if let Ok((other, has)) = select(attrs | REX_W, opcode) {
            if DATA[table::FLAGS + usize::from(other)] & 2 == 0 {
                uid = other;
                has_modrm = has;
            }
        }
    } else if !absolute && ((mode == Mode::X16) ^ p.op_size) && !rex_ret && attrs & OPSIZE == 0 {
        if let Ok((other, has)) = select(attrs | OPSIZE, opcode) {
            if table::EQUIV16.binary_search(&(uid, other)).is_ok()
                && !(STABLE && matches!((uid, other), (496, 805) | (806, 495)))
            {
                uid = other;
                has_modrm = has;
            }
        }
    } else if map == 0 && opcode == 0x90 && p.rex & 1 != 0 {
        (uid, has_modrm) = select(attrs, 0x91)?;
    }
    if uid == 0 || (p.lock && DATA[table::FLAGS + usize::from(uid)] & 1 == 0) {
        return Err(input.invalid());
    }
    let v = p.vector.as_ref();
    let base_ext = (p.rex & 1) << 3;
    let mut opcode_bytes = [0; 4];
    if vector {
        let raw = &bytes[start..prefix_end];
        opcode_bytes[..raw.len()].copy_from_slice(raw);
    } else if map != 0 {
        opcode_bytes[..2].copy_from_slice(&[0x0f, opcode]);
    } else {
        opcode_bytes[0] = opcode;
    }
    let stable_xacquire = if let [first @ (0xf2 | 0xf3), next, ..] = bytes {
        if *next == 0xf0
            || matches!(next,0x86..=0x87|0x90..=0x97)
            || *first == 0xf3 && matches!(next,0x88..=0x89|0xc6..=0xc7)
        {
            *first
        } else {
            0
        }
    } else {
        0
    };
    Ok(Encoding {
        uid,
        stable: STABLE,
        stable_xacquire,
        prefix,
        opcode_bytes,
        map,
        opcode,
        pos: input.pos,
        has_modrm: has_modrm || map == 7,
        rex: p.rex,
        reg_ext: ((p.rex & 4) << 1) | v.map_or(0, |v| v.reg_high),
        rm_ext: base_ext | v.map_or(0, |v| v.rm_high),
        index_ext: (p.rex & 2) << 2,
        base_ext,
        vvvv: v.map_or(0, |v| v.vvvv),
        mask: v.map_or(0, |v| v.mask),
        rounding: v.map_or(0, |v| v.rounding),
        op_bits: if rex_w {
            64
        } else if (mode == Mode::X16) ^ p.op_size {
            16
        } else {
            32
        },
        addr_bits,
        segment: p.segment,
        ds_prefix: p.ds_prefix,
        lock: p.lock,
        repeat: p.repeat,
        vector,
        evex: attrs & EVEX != 0,
    })
}
