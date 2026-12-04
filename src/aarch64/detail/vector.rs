//! Predicate, vector-list and matrix detail mapping derived from AArch64Mapping.c.
use super::{Access, Detail, Layout, Method, Piece, Register, Value};

fn element(suffix: u8) -> u16 {
    match suffix {
        b'b' => 8,
        b'h' => 16,
        b's' => 32,
        b'd' => 64,
        b'q' => 128,
        _ => 0,
    }
}

fn tile_layout(id: u16) -> Option<u16> {
    let r = Register(id);
    Some(match r {
        Register::ZA => (8 << 8 | 64) + 1, // AARCH64LAYOUT_VL_COMPLETE
        Register::ZAB0 => 8,
        _ if (Register::ZAH0.0..=Register::ZAH1.0).contains(&id) => 16,
        _ if (Register::ZAS0.0..=Register::ZAS3.0).contains(&id) => 32,
        _ if (Register::ZAD0.0..=Register::ZAD7.0).contains(&id) => 64,
        _ if (Register::ZAQ0.0..=Register::ZAQ15.0).contains(&id) => 128,
        _ => return None,
    })
}

fn is_pred(id: u16) -> bool {
    (Register::P0.0..=Register::P15.0).contains(&id)
        || (Register::PN0.0..=Register::PN15.0).contains(&id)
}

fn matrix(tile: Register, vertical: bool) -> Value {
    Value::Matrix {
        kind: 1,
        tile,
        slice: None,
        offset: u16::MAX,
        end: None,
        vertical,
    }
}

pub(super) fn register(
    d: &mut Detail,
    id: u16,
    acc: Access,
    kind: u8,
    method: Option<Method>,
    range_end: bool,
    raw_id: Option<u16>,
) {
    if kind & 64 != 0 {
        match d.operands.last_mut().map(|op| &mut op.value) {
            Some(Value::Matrix { kind, slice, .. }) => {
                *kind = 2;
                *slice = Some(Register(id));
                return;
            }
            Some(Value::Predicate { vector_select, .. }) => {
                *vector_select = Some(Register(id));
                return;
            }
            _ => {}
        }
    }
    let typed_list = matches!(method, Some(Method::TypedVectorList(..)));
    if range_end && typed_list {
        if let Some(Value::Register(first)) = d.operands.last().map(|op| op.value) {
            for mid in first.0 + 1..id.min(first.0 + 4) {
                let mut copy = d.operands.last().unwrap().clone();
                copy.value = Value::Register(Register(mid));
                d.operands.push(copy);
            }
        }
    }
    let mut arrangement = match method {
        Some(Method::SVERegOp(ch)) => element(ch),
        Some(Method::Matrix(width) | Method::PredicateAsCounter(width)) => u16::from(width),
        Some(Method::TypedVectorList(lanes, ch)) => (u16::from(lanes) << 8) | element(ch),
        _ => 0,
    };
    let value = if let Some(fallback) = tile_layout(id) {
        if !matches!(method, Some(Method::Matrix(_))) {
            arrangement = fallback;
        }
        matrix(
            Register(id),
            matches!(method, Some(Method::MatrixTileVector(1))),
        )
    } else if is_pred(id) {
        let original = Register(raw_id.unwrap_or(id));
        // A PPR pair is a single MC operand. The reference groups its two
        // components as the predicate and its vector selector.
        if let Some(Value::Predicate {
            reg, vector_select, ..
        }) = d.operands.last_mut().map(|o| &mut o.value)
        {
            if typed_list && *reg == original && vector_select.is_none() {
                *vector_select = Some(original);
                return;
            }
        }
        Value::Predicate {
            reg: original,
            vector_select: None,
            index: -1,
        }
    } else {
        Value::Register(Register(id))
    };
    let op = d.push(value, acc);
    op.arrangement = arrangement;
    op.vector_register = matches!(method, Some(Method::VRegOperand))
        || (typed_list && (Register::Q0.0..=Register::Q31.0).contains(&id));
    op.list_member = matches!(
        method,
        Some(Method::TypedVectorList(..) | Method::MatrixTileList)
    );
}

pub(super) fn bound_imm(d: &mut Detail, n: i64, kind: u8, method: Option<Method>) -> bool {
    if kind & 64 == 0 {
        return false;
    }
    match d.operands.last_mut().map(|op| &mut op.value) {
        Some(Value::Matrix { offset, end, .. }) => {
            *offset = n as u16;
            if let Some(Method::ImmRangeScale(_, step)) = method {
                *end = Some(n as u16 + u16::from(step));
            }
            true
        }
        Some(Value::Predicate {
            vector_select,
            index,
            ..
        }) => {
            if vector_select.is_none() {
                *vector_select = Some(Register(n as u16));
            } else {
                *index = n as i32;
            }
            true
        }
        _ => false,
    }
}

pub(super) fn lane(d: &mut Detail, n: i64) {
    let Some(last) = d.operands.last_mut() else {
        return;
    };
    if last.list_member {
        for op in d.operands.iter_mut().rev().take_while(|op| op.list_member) {
            op.lane = Some(n as i32);
        }
    } else {
        last.lane = Some(n as i32);
    }
}

fn text(piece: &Piece) -> &str {
    match piece {
        Piece::Literal(s) | Piece::Reg { spelling: s, .. } | Piece::Named { name: s, .. } => s,
        _ => "",
    }
}

fn zero_alias(d: &mut Detail, layout: &Layout) {
    if !(layout.alias && layout.mnemonic == "zero" && d.operands.is_empty()) {
        return;
    }
    for s in layout.pieces.iter().map(text) {
        for name in s.trim_matches(['{', '}', ' ']).split(',').map(str::trim) {
            let tile = match name {
                "za" => Register::ZA,
                "za0.h" => Register::ZAH0,
                "za1.h" => Register::ZAH1,
                "za0.s" => Register::ZAS0,
                "za1.s" => Register::ZAS1,
                "za2.s" => Register::ZAS2,
                "za3.s" => Register::ZAS3,
                _ => continue,
            };
            let op = d.push(matrix(tile, false), Access::WRITE);
            if tile != Register::ZA {
                op.arrangement = tile_layout(tile.0).unwrap();
            }
        }
    }
}

fn implicit_operands(d: &mut Detail, layout: &Layout, opcode: &str) {
    let mnemonic = layout.mnemonic;
    if !layout.alias {
        // These compares encode the zero operand in the opcode.
        if opcode.ends_with("rz") && matches!(mnemonic, "cmeq" | "cmge" | "cmgt" | "cmle" | "cmlt")
        {
            d.push(Value::Immediate(0), Access::READ);
        } else if (opcode.ends_with("rz") || opcode.contains("_PPzZ0_"))
            && matches!(
                mnemonic,
                "fcmeq" | "fcmge" | "fcmgt" | "fcmle" | "fcmlt" | "fcmne"
            )
        {
            d.push(
                Value::System {
                    kind: 42,
                    subtype: 40,
                    value: 0,
                },
                Access(0),
            );
        }
        return;
    }

    if mnemonic == "smstart" {
        let kind = layout.pieces.iter().find_map(|piece| match text(piece) {
            "sm" => Some(1),
            "za" => Some(2),
            _ => None,
        });
        if let Some(value) = kind {
            d.push(
                Value::System {
                    kind: 43,
                    subtype: 20,
                    value,
                },
                Access(0),
            );
        }
    }
    if !matches!(
        mnemonic,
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
    // TableGen prints the post-increment for these aliases as a constant suffix.
    let displacement = layout
        .pieces
        .last()
        .and_then(|piece| text(piece).rsplit_once("], #"))
        .and_then(|(_, imm)| imm.parse::<i64>().ok());
    if let (Some(disp), Some(last)) = (displacement, d.operands.last_mut()) {
        if let Value::Register(base) = last.value {
            last.value = Value::Memory(super::Memory {
                base: Some(base),
                index: None,
                displacement: disp,
            });
            last.access = if mnemonic.starts_with("ld") {
                Access::READ
            } else {
                Access::WRITE
            };
            d.post_index = true;
        }
    }
}

// Some TableGen assembly templates encode arrangements as literal suffixes.
// Reproduce Capstone's comma indexing across both register lists and memory.
pub(super) fn finish(d: &mut Detail, layout: &Layout, opcode: &str, display_layout: &Layout) {
    implicit_operands(d, layout, opcode);
    zero_alias(d, layout);
    if d.operands.is_empty() {
        return;
    }
    if matches!(opcode, "MUL53HI" | "MUL53LO") {
        for op in d.operands.iter_mut().take(2) {
            op.arrangement = 2 << 8 | 64;
        }
        return;
    }
    let total_commas = display_layout
        .pieces
        .iter()
        .map(|p| text(p).bytes().filter(|&c| c == b',').count())
        .sum::<usize>();
    let mut comma = 0;
    for p in &display_layout.pieces {
        let s = text(p).as_bytes();
        for (i, ch) in s.iter().enumerate() {
            if *ch == b',' {
                comma += 1;
            }
            if *ch != b'.' {
                continue;
            }
            let mut chars = s[i + 1..].iter().copied().peekable();
            let mut lanes = 0u16;
            while let Some(n @ b'0'..=b'9') = chars.peek().copied() {
                chars.next();
                lanes = lanes.saturating_mul(10).saturating_add(u16::from(n - b'0'));
            }
            let width = element(chars.next().unwrap_or(0));
            if width == 0 {
                continue;
            }
            let last = d.operands.len() - 1;
            let index = if comma == total_commas {
                last
            } else {
                comma.min(last)
            };
            let op = &mut d.operands[index];
            if op.arrangement == 0 && matches!(op.value, Value::Register(_) | Value::Matrix { .. })
            {
                op.arrangement = lanes << 8 | width;
            }
        }
    }
}
