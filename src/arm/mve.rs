//! Thumb low-overhead loop control and M-profile vector memory and predicates.
use super::*;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Immediate,
    VectorImmediate,
    Gather,
    LowImmediate,
    Interleave,
    Carry,
    LongShift,
    PredicateNot,
    PairToScalar,
    PairToVector,
    PredVector,
    CountPredicate,
    PredScalar,
    Loop,
    LoopUpdate,
}
include!("simd/mve_extra.rs");

fn q(n: u32) -> R {
    R(R::Q0.0 + n as u16)
}
fn vector(r: R, access: Access) -> Operand {
    Operand {
        value: OperandValue::Register(r),
        access,
        shift: None,
    }
}
fn loop_control(c: Ctx, w: u32, id: Id, name: &str, f: Family) -> Result<Instruction, DecodeError> {
    let rn = (w >> 16) & 15;
    if id == Id::LCTP || (matches!(id, Id::DLS | Id::DLSTP) && rn == 15) {
        if w & !0x00300ffe != 0xf00fe001 {
            return Err(c.invalid());
        }
        return Ok(c.instruction(Id::LCTP, "lctp", vec![]));
    }
    let end = matches!(id, Id::LE | Id::LETP);
    let mut ops = if !end {
        vec![reg(14, WR), reg(rn, RD)]
    } else if id == Id::LETP || f == Family::LoopUpdate {
        vec![reg(14, RD)]
    } else {
        vec![]
    };
    let mut target = None;
    if end || matches!(id, Id::WLS | Id::WLSTP) {
        let delta = ((((w >> 11) & 1) | (w & 2046)) << 1) as i32;
        let addr = relative(c.address.wrapping_add(4), if end { -delta } else { delta });
        ops.push(imm(addr as i64));
        target = Some(addr);
    }
    let mut i = c.instruction(id, name, ops);
    if target.is_some() {
        i.branch(Flow::Conditional, target, Some(Mode::Thumb));
    }
    Ok(i)
}
pub(super) fn loops(c: Ctx, w: u32) -> Option<Result<Instruction, DecodeError>> {
    if w & 0xf800_8001 != 0xf000_8001 {
        return None;
    }
    crate::tablegen::traverse(
        include_bytes!("simd/Thumb232.bin"),
        w,
        |n| simd::feature(c, n),
        |op, _, _| {
            let idx = EXTRA.binary_search_by_key(&op, |s| s.0).ok()?;
            let (_, id, name, kind) = EXTRA[idx];
            matches!(kind, Family::Loop | Family::LoopUpdate)
                .then(|| loop_control(c, w, id, name, kind))
        },
    )
}

/// The public mask packs successive E bits from the second slot and a low terminator.
pub(super) fn mask_detail(suffix: &str) -> u8 {
    suffix
        .bytes()
        .fold(0, |v, b| (v | u8::from(b == b'e')) << 1)
        | 1
}
fn predicate(
    mut c: Ctx,
    w: u32,
    id: Id,
    name: &str,
    f: Family,
) -> Result<Instruction, DecodeError> {
    let scalar = f == Family::PredScalar;
    let mut ops = vec![];
    if id != Id::VPST {
        let code = ((w >> 7) & 1) | ((if scalar { w >> 5 } else { w } & 1) << 1) | ((w >> 10) & 4);
        c.cc = Some(
            match name
                .split_once('.')
                .expect("generated compare type")
                .1
                .as_bytes()[0]
            {
                b'i' => (code & 1) as u8,
                b'u' => {
                    if code & 1 == 0 {
                        2
                    } else {
                        8
                    }
                }
                b's' => [10, 11, 12, 13][(code & 3) as usize],
                _ => match code {
                    0 => 0,
                    1 => 1,
                    4 => 10,
                    5 => 11,
                    6 => 12,
                    7 => 13,
                    _ => return Err(c.invalid()),
                },
            },
        );
        let right = if !scalar {
            q((w >> 1) & 7)
        } else if w & 15 == 15 {
            R::ZR
        } else {
            gpr(w & 15)
        };
        ops.extend([vector(q((w >> 17) & 7), RD), vector(right, RD)]);
    }
    let mut i = c.instruction(id, name, ops);
    if id == Id::VCMP {
        i.vector_predicable = true;
        if i.condition == Some(2) {
            i.registers_read.retain(|r| *r != R::CPSR);
        }
        return Ok(i);
    }
    let mask = ((w >> 13) & 7) | ((w >> 19) & 8);
    if mask == 0 {
        return Err(c.invalid());
    }
    let mut suffix = String::new();
    let mut schedule = 1u8;
    let mut otherwise = false;
    for (slot, b) in (mask.trailing_zeros() + 1..4).rev().enumerate() {
        otherwise ^= mask & (1 << b) != 0;
        suffix.push(if otherwise { 'e' } else { 't' });
        schedule |= (if otherwise { 2 } else { 1 }) << (2 * (slot + 1));
    }
    if id == Id::VPT {
        i.write(R::VPR);
    } else {
        i.read(R::VPR);
    }
    let pos = i.mnemonic.find('.').unwrap_or(i.mnemonic.len());
    i.mnemonic.insert_str(pos, &suffix);
    i.predicate_mask = Some(mask_detail(&suffix));
    i.vpt_schedule = schedule;
    Ok(i)
}
pub(super) fn extra(c: Ctx, w: u32, op: u16) -> Option<Result<Instruction, DecodeError>> {
    let (_, id, name, f) = EXTRA[EXTRA.binary_search_by_key(&op, |s| s.0).ok()?];
    Some(match f {
        Family::PredScalar | Family::PredVector => predicate(c, w, id, name, f),
        Family::LongShift => {
            let hi = (w >> 9) & 7;
            let rm = reg((w >> 12) & 15, RD);
            let (id, ops) = if hi == 7 {
                let remapped = if matches!(id, Id::ASRL | Id::SQRSHRL) {
                    Id::SQRSHR
                } else {
                    Id::UQRSHL
                };
                (remapped, vec![reg((w >> 16) & 15, RW), rm])
            } else {
                let mut ops = vec![reg((w >> 16) & 14, RW), reg(hi * 2 + 1, RW)];
                if matches!(id, Id::SQRSHRL | Id::UQRSHLL) {
                    ops.push(imm(if w & 128 != 0 { 48 } else { 64 }));
                }
                ops.push(rm);
                (id, ops)
            };
            let mut i = c.instruction(id, id.name().expect("named shift"), ops);
            i.writeback = true;
            Ok(i)
        }
        Family::PairToScalar | Family::PairToVector => {
            let to_vector = f == Family::PairToVector;
            let lane = ((w >> 4) & 1) as u8;
            let elem = |n| Operand {
                value: OperandValue::VectorElement {
                    reg: q((w >> 13) & 7),
                    lane: n,
                },
                access: if to_vector { RW } else { RD },
                shift: None,
            };
            let a = if to_vector { RD } else { WR };
            let (r1, r2) = (reg(w & 15, a), reg((w >> 16) & 15, a));
            let mut i = c.instruction(
                id,
                name,
                if to_vector {
                    vec![elem(lane + 2), elem(lane), r1, r2]
                } else {
                    vec![r1, r2, elem(lane + 2), elem(lane)]
                },
            );
            i.writeback = to_vector;
            Ok(i)
        }
        Family::Carry | Family::PredicateNot => {
            let ops = if f == Family::Carry {
                vec![
                    vector(q((w >> 13) & 7), RW),
                    vector(q((w >> 17) & 7), RD),
                    vector(q((w >> 1) & 7), RD),
                ]
            } else {
                vec![]
            };
            let mut i = c.instruction(id, name, ops);
            i.writeback = f == Family::Carry;
            i.vector_predicable = true;
            Ok(i)
        }
        Family::CountPredicate => {
            let mut i = c.instruction(id, name, vec![reg((w >> 16) & 15, RD)]);
            i.vector_predicable = true;
            Ok(i)
        }
        Family::Loop | Family::LoopUpdate => loop_control(c, w, id, name, f),
        _ => transfer(c, w, id, name, f),
    })
}
fn transfer(c: Ctx, w: u32, id: Id, name: &str, f: Family) -> Result<Instruction, DecodeError> {
    let rd = (w >> 13) & 7;
    let rn = (w >> 16) & 15;
    let load = name.starts_with("vld");
    let mut wb = false;
    let mem_access = if load { RD } else { WR };
    let mut addr = memory(rn, None, 0, false, mem_access);
    let OperandValue::Memory(ref mut m) = addr.value else {
        unreachable!()
    };
    let dest = if f == Family::Interleave {
        let count = if name.as_bytes()[3] == b'2' { 2 } else { 4 };
        if rd + count > 8 {
            return Err(c.invalid());
        }
        wb = w & (1 << 21) != 0;
        Operand {
            value: OperandValue::VectorList {
                first: q(rd),
                count: count as u8,
                stride: 1,
                lane: None,
                all_lanes: false,
            },
            access: if load { RW } else { RD },
            shift: None,
        }
    } else {
        let scale = match id {
            Id::VLDRB | Id::VSTRB => 0,
            Id::VLDRH | Id::VSTRH => 1,
            Id::VLDRW | Id::VSTRW => 2,
            _ => 3,
        };
        match f {
            Family::Gather => {
                m.index = Some(q((w >> 1) & 7));
                if w & 1 != 0 && scale != 0 {
                    m.shift = Some(Shift {
                        kind: ShiftKind::Uxtw,
                        amount: ShiftAmount::Immediate(scale),
                    });
                }
            }
            _ => {
                wb = w & (1 << 21) != 0;
                if f == Family::LowImmediate {
                    m.base = gpr(rn & 7);
                }
                if f == Family::VectorImmediate {
                    m.base = q((w >> 17) & 7);
                }
                m.post_index = wb && w & (1 << 24) == 0;
                let v = ((w & 127) << scale) as i32;
                m.displacement = if w & (1 << 23) != 0 { v } else { -v };
                m.subtract = m.post_index && v == 0 && w & (1 << 23) == 0;
            }
        }
        vector(q(rd), if load { WR } else { RD })
    };
    let mut i = c.instruction(id, name, vec![dest, addr]);
    i.zero_displacement = matches!(
        f,
        Family::Immediate | Family::LowImmediate | Family::VectorImmediate
    ) && w & (1 << 23) == 0
        || (f == Family::Immediate && wb && w & (1 << 24) != 0);
    i.writeback = wb;
    i.vector_predicable = f != Family::Interleave;
    Ok(i)
}

/// The M-profile vector state save/restore instructions share a VFP encoding
/// with floating-point status and security context transfers.
pub(super) fn status_memory(c: Ctx, w: u32) -> Option<Instruction> {
    if w & 0xfe00_0f80 != 0xec00_0f80 {
        return None;
    }
    let status = crate::tablegen::traverse(
        include_bytes!("simd/VFP32.bin"),
        w,
        |p| simd::feature(c, p),
        |op, _, _| {
            STATUS_MEMORY
                .binary_search_by_key(&op, |s| s.0)
                .ok()
                .map(|k| STATUS_MEMORY[k].1)
        },
    )?;
    let load = w & (1 << 20) != 0;
    let up = w & (1 << 23) != 0;
    let wb = w & (1 << 21) != 0;
    let post = wb && w & (1 << 24) == 0;
    let offset = ((w & 127) << 2) as i32;
    let mut addr = memory(
        (w >> 16) & 15,
        None,
        if up { offset } else { -offset },
        post,
        if load { RD } else { WR },
    );
    if let OperandValue::Memory(ref mut m) = addr.value {
        m.subtract = post && offset == 0 && !up;
    }
    let (id, name) = if load {
        (Id::VLDR, "vldr")
    } else {
        (Id::VSTR, "vstr")
    };
    let mut i = c.instruction(
        id,
        name,
        vec![vector(status, if load { WR } else { RD }), addr],
    );
    i.writeback = wb;
    i.zero_displacement = wb || !up;
    if !matches!(status, R::VPR | R::P0) {
        if load {
            i.read(R::FPSCR);
        } else {
            i.write(R::FPSCR);
            i.updates_flags = true;
        }
    }
    Some(i)
}
