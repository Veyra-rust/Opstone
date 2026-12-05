//! Advanced SIMD structure loads and stores in A32 and T32 encodings.
//! Field rules follow ARMDisassembler.c's DecodeVLDST*, DecodeV[LS]*LN and
//! DecodeVLD*Dup callbacks at the pinned revision. See NOTICE.
use super::*;

#[derive(Clone, Copy)]
struct Structure {
    elements: u8,
    count: u8,
    stride: u8,
    element_bits: u8,
    alignment: u16,
    lane: Option<u8>,
    all_lanes: bool,
}

fn multiple(w: u32, first: u8) -> Option<Structure> {
    let kind = (w >> 8) & 15;
    let (elements, count, stride) = match kind {
        0 => (4, 4, 1),
        1 => (4, 4, 2),
        2 => (1, 4, 1),
        3 => (2, 4, 1),
        4 => (3, 3, 1),
        5 => (3, 3, 2),
        6 => (1, 3, 1),
        7 => (1, 1, 1),
        8 => (2, 2, 1),
        9 => (2, 2, 2),
        10 => (1, 2, 1),
        _ => return None,
    };
    let align = (w >> 4) & 3;
    let size = (w >> 6) & 3;
    if (size == 3 && elements != 1)
        || (align >= 2 && matches!(kind, 4..=7))
        || (align == 3 && matches!(kind, 8..=10))
        || (count == 2 && first + stride > 31)
    {
        return None;
    }
    Some(Structure {
        elements,
        count,
        stride,
        element_bits: 8 << size,
        alignment: if align == 0 { 0 } else { 32 << align },
        lane: None,
        all_lanes: false,
    })
}

fn element(w: u32, first: u8, elements: u8) -> Option<Structure> {
    let size = ((w >> 10) & 3) as u8;
    let encoded = ((w >> 4) & 15) as u8;
    let bits = 8 << size;
    let lane = encoded >> (size + 1);
    let stride = if size > 0 && encoded & (1 << size) != 0 {
        2
    } else {
        1
    };
    let align_bits = encoded & ((1 << size.max(1)) - 1);
    let alignment = match (elements, size, align_bits) {
        (_, _, 0) => 0,
        (1, 1, 1) => 16,
        (1, 2, 3) => 32,
        (2, _, 1) => 2 * u16::from(bits),
        (4, 0 | 1, 1) => 4 * u16::from(bits),
        (4, 2, 1) => 64,
        (4, 2, 2) => 128,
        _ => return None,
    };
    if elements == 1 && stride == 2 || first + (elements - 1) * stride > 31 {
        return None;
    }
    Some(Structure {
        elements,
        count: elements,
        stride,
        element_bits: bits,
        alignment,
        lane: Some(lane),
        all_lanes: false,
    })
}
fn replicate(w: u32, first: u8, elements: u8) -> Option<Structure> {
    let size = ((w >> 6) & 3) as u8;
    let t = ((w >> 5) & 1) as u8;
    let aligned = w & 16 != 0;
    if w & (1 << 21) == 0
        || size == 3 && !(elements == 4 && aligned)
        || aligned && (elements == 3 || elements == 1 && size == 0)
    {
        return None;
    }
    let bits = 8 << size.min(2);
    let (count, stride) = if elements == 1 {
        (1 + t, 1)
    } else {
        (elements, 1 + t)
    };
    if count == 2 && first + stride > 31 {
        return None;
    }
    let alignment = if !aligned {
        0
    } else if elements == 4 && size >= 2 {
        if size == 2 {
            64
        } else {
            128
        }
    } else {
        u16::from(elements) * u16::from(bits)
    };
    Some(Structure {
        elements,
        count,
        stride,
        element_bits: bits,
        alignment,
        lane: None,
        all_lanes: true,
    })
}

pub(super) fn is_encoding(c: Ctx, w: u32) -> bool {
    w & 0xff10_0000
        == match c.mode {
            Mode::Arm => 0xf400_0000,
            Mode::Thumb => 0xf900_0000,
        }
}
pub(super) fn decode(c: Ctx, w: u32) -> Option<Instruction> {
    if !is_encoding(c, w) {
        return None;
    }
    let first = (((w >> 12) & 15) | ((w >> 18) & 16)) as u8;
    let elements = (((w >> 8) & 3) + 1) as u8;
    let list = if w & (1 << 23) == 0 {
        multiple(w, first)?
    } else if (w >> 10) & 3 == 3 {
        replicate(w, first, elements)?
    } else {
        element(w, first, elements)?
    };
    let load = w & (1 << 21) != 0;
    let base = (w >> 16) & 15;
    let offset = w & 15;
    let index = (offset != 13 && offset != 15).then_some(offset);
    let mut address = memory(
        base,
        index,
        0,
        index.is_some() && list.elements <= 2 && list.lane.is_none(),
        if load { RD } else { WR },
    );
    if let OperandValue::Memory(m) = &mut address.value {
        m.alignment = list.alignment;
    }
    let vec = Operand {
        value: OperandValue::VectorList {
            first: R(R::D0.0 + u16::from(first)),
            count: list.count,
            stride: list.stride,
            lane: list.lane,
            all_lanes: list.all_lanes,
        },
        access: if !load {
            RD
        } else if list.lane.is_some() {
            RW
        } else {
            WR
        },
        shift: None,
    };
    let id = if load {
        [Id::VLD1, Id::VLD2, Id::VLD3, Id::VLD4]
    } else {
        [Id::VST1, Id::VST2, Id::VST3, Id::VST4]
    }[usize::from(list.elements - 1)];
    let name = format!("{}.{}", id.name()?, list.element_bits);
    let mut ins = c.instruction(id, &name, vec![vec, address]);
    ins.writeback = offset != 15;
    Some(ins)
}
