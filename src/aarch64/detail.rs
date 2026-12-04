//! Resolve typed operand recipes and mapping tables without parsing assembly text.
use super::decode::{ties, Raw, RawOperand};
use super::metadata::Meta;
use super::writer::{self, ImmStyle, Layout, Method, Piece};
use super::{Access, Memory, Operand, OperandValue as Value, Register};
mod memory;
mod system;
mod vector;

pub(super) struct Detail {
    pub operands: Vec<Operand>,
    pub read: Vec<Register>,
    pub written: Vec<Register>,
    pub writeback: bool,
    pub post_index: bool,
    pub condition: Option<u8>,
    pub updates_flags: bool,
}
fn add(list: &mut Vec<Register>, reg: Register) {
    if !list.contains(&reg) {
        list.push(reg);
    }
}
fn shift(name: &str) -> u8 {
    match name {
        "lsl" => 1,
        "msl" => 2,
        "lsr" => 3,
        "asr" => 4,
        "ror" => 5,
        _ => 0,
    }
}
fn ext(name: &str) -> Option<u8> {
    [
        "uxtb", "uxth", "uxtw", "uxtx", "sxtb", "sxth", "sxtw", "sxtx",
    ]
    .iter()
    .position(|n| *n == name)
    .map(|i| i as u8 + 1)
}
fn sys(kind: u8, subtype: u8, value: i64) -> Value {
    Value::System {
        kind,
        subtype,
        value,
    }
}
fn raw_imm(raw: &Raw, i: usize) -> Option<i64> {
    match raw.operands.get(i)? {
        RawOperand::Imm(x) => Some(*x),
        _ => None,
    }
}
fn apply_modifier(op: &mut Operand, name: &str, amount: Option<u32>) {
    let s = shift(name);
    if s != 0 {
        op.shift = Some((s, amount.unwrap_or(0)));
    }
    if let Some(e) = ext(name) {
        op.extender = Some(e);
        if let Some(n) = amount {
            op.shift = Some((1, n));
        }
    }
}
impl Detail {
    fn push(&mut self, value: Value, access: Access) -> &mut Operand {
        self.operands.push(Operand::new(value, access));
        self.operands.last_mut().unwrap()
    }
    fn memory(&mut self, access: Access) -> &mut Operand {
        if !matches!(
            self.operands.last().map(|o| o.value),
            Some(Value::Memory(Memory {
                index: None,
                displacement: 0,
                ..
            }))
        ) {
            self.push(Value::Memory(Memory::default()), access);
        }
        self.operands.last_mut().unwrap()
    }
    fn finish_access(&mut self) {
        for op in &self.operands {
            let (reg, extra) = match op.value {
                Value::Register(r) => (Some(r), None),
                Value::Memory(m) => {
                    if let Some(base) = m.base {
                        add(&mut self.read, base);
                        if self.writeback {
                            add(&mut self.written, base);
                        }
                    }
                    (None, m.index)
                }
                Value::Matrix { tile, slice, .. } => (Some(tile), slice),
                Value::Predicate {
                    reg, vector_select, ..
                } => (Some(reg), vector_select),
                _ => (None, None),
            };
            if let Some(r) = reg {
                if op.access.reads() {
                    add(&mut self.read, r);
                }
                if op.access.writes() {
                    add(&mut self.written, r);
                }
            }
            if let Some(r) = extra {
                add(&mut self.read, r);
            }
            if let Some((6..=10, id)) = op.shift {
                add(&mut self.read, Register(id as u16));
            }
        }
        self.updates_flags |= self.written.contains(&Register::NZCV);
    }
}
fn access(meta: &Meta, tied: &[(u8, u8)], idx: usize) -> (u8, Access) {
    let (kind, mut flags) = meta.ops.get(idx).copied().unwrap_or_default();
    if tied
        .iter()
        .any(|&(a, b)| usize::from(a) == idx || usize::from(b) == idx)
    {
        flags |= if flags == 1 { 2 } else { 1 };
    }
    (kind, Access(flags))
}

pub(super) fn collect(
    raw: &Raw,
    display: &Layout,
    real: Option<&Layout>,
    generated: bool,
    address: u64,
    unsigned: bool,
) -> Detail {
    let (name, meta) = super::metadata::opcode(raw.opcode);
    let layout = real.unwrap_or(display);
    use Method::*;
    let tied = ties(raw.opcode);
    let mut d = Detail {
        operands: Vec::with_capacity(raw.operands.len()),
        read: meta.read.iter().copied().map(Register).collect(),
        written: meta.write.iter().copied().map(Register).collect(),
        writeback: !tied.is_empty(),
        post_index: false,
        condition: None,
        updates_flags: false,
    };
    let m = layout.mnemonic;
    let mut methods = [None; 32];
    if real.is_some() || generated {
        for (method, i) in writer::methods(raw, layout.alias) {
            if let Some(slot) = methods.get_mut(i) {
                *slot = Some(method);
            }
        }
    }
    let mut range_end = false;
    let mut range_index = None;
    if name == "Bcc" || name == "BCcc" {
        d.condition = raw_imm(raw, 0).map(|n| n as u8);
    }
    for piece in &layout.pieces {
        match *piece {
            Piece::Literal(s) => {
                range_end = s.contains(" - ");
            }
            Piece::Modifier { name, amount, .. } => {
                if let Some(op) = d.operands.last_mut() {
                    apply_modifier(op, name, amount)
                }
            }
            Piece::Lane { value, .. } => vector::lane(&mut d, value),
            Piece::Reg { index, id, .. } => {
                let (kind, acc) = access(meta, tied, index);
                let method = methods[index];
                if kind & 128 != 0 {
                    if tied.iter().any(|&(src, _)| src as usize == index) {
                        add(&mut d.written, Register(id));
                    }
                    let op = d.memory(if meta.mem != 0 { Access(meta.mem) } else { acc });
                    if let Some(SVERegOp(s) | RegWithShiftExtend(_, _, _, s)) = method {
                        op.arrangement = match s {
                            b'b' => 8,
                            b'h' => 16,
                            b's' => 32,
                            b'd' => 64,
                            b'q' => 128,
                            _ => 0,
                        };
                    }
                    if let Value::Memory(ref mut mem) = op.value {
                        if mem.base.is_some() {
                            mem.index = Some(Register(id));
                        } else {
                            mem.base = Some(Register(id));
                        }
                    }
                    continue;
                }
                let original = match raw.operands.get(index) {
                    Some(RawOperand::Reg(r)) => Some(*r),
                    _ => None,
                };
                vector::register(&mut d, id, acc, kind, method, range_end, original);
                range_end = false;
                if let Some(op) = d.operands.last_mut() {
                    let shifted = matches!(method, Some(ShiftedRegister))
                        || matches!(methods.get(index + 1), Some(Some(Shifter)));
                    if shifted && raw_imm(raw, index + 1) == Some(0) {
                        op.shift = Some((1, 0));
                    }
                    if matches!(method, Some(ExtendedRegister))
                        || matches!(methods.get(index + 1), Some(Some(ArithExtend)))
                    {
                        if let Some(v) = raw_imm(raw, index + 1) {
                            op.extender = Some(1 + (v as u8 >> 3 & 7));
                            op.shift = Some((1, v as u32 & 7));
                        }
                    }
                }
            }
            Piece::Imm { index, .. } | Piece::Named { index, .. } | Piece::Fp { index, .. } => {
                let method = methods[index];
                let n = match *piece {
                    Piece::Imm { value, .. } | Piece::Named { value, .. } => value,
                    _ => 0,
                };
                let (kind, acc) = access(meta, tied, index);
                if matches!(method, Some(CondCode | InverseCondCode))
                    && matches!(piece, Piece::Named { .. })
                {
                    d.condition = Some(n as u8);
                    continue;
                }
                if let Some(value) = system::operand(method, m, n, piece, raw, index) {
                    if matches!(
                        value,
                        Value::System {
                            kind: 41,
                            subtype: 18,
                            value: 0xda10 | 0xdce3 | 0xdcf3 | 0x9ce3 | 0x9cf3
                        }
                    ) {
                        d.updates_flags = true;
                    }
                    if matches!(name, "MRS" | "MSR")
                        && matches!(value, Value::System { value: 0xda10, .. })
                    {
                        if name == "MRS" {
                            add(&mut d.read, Register::NZCV)
                        } else {
                            add(&mut d.written, Register::NZCV)
                        }
                    }
                    d.push(
                        value,
                        if matches!(value, Value::System { .. }) {
                            Access(0)
                        } else {
                            acc
                        },
                    );
                    continue;
                }
                if range_index == Some(index) {
                    range_index = None;
                    continue;
                }
                if let Some(ImmRangeScale(_, step)) = method {
                    range_index = Some(index);
                    if !vector::bound_imm(&mut d, n, kind, method) {
                        d.push(
                            Value::ImmediateRange {
                                first: n as u16,
                                offset: (n + i64::from(step)) as u16,
                            },
                            acc,
                        );
                    }
                    continue;
                }
                if vector::bound_imm(&mut d, n, kind, method) {
                    continue;
                }
                let mut value = n;
                if matches!(method, Some(AlignedLabel | AdrAdrpLabel)) {
                    value = match (raw_imm(raw, index), method, name) {
                        (Some(offset), Some(AlignedLabel), _) => {
                            address.wrapping_add_signed(offset.wrapping_mul(4)) as i64
                        }
                        (Some(offset), _, "ADRP") => {
                            (address & !4095).wrapping_add_signed(offset.wrapping_mul(4096)) as i64
                        }
                        (Some(offset), _, _) => address.wrapping_add_signed(offset) as i64,
                        _ => 0,
                    };
                }
                let post = d.writeback
                    && matches!(
                        d.operands.last().map(|o| o.value),
                        Some(Value::Memory(Memory {
                            displacement: 0,
                            ..
                        }))
                    );
                if kind & 128 != 0 || post {
                    if let Value::Memory(ref mut mem) = d
                        .memory(if meta.mem != 0 { Access(meta.mem) } else { acc })
                        .value
                    {
                        mem.displacement = value;
                    }
                    d.post_index |= post && kind & 128 == 0;
                    continue;
                }
                let value = match *piece {
                    Piece::Fp { value, .. } => Value::FloatingPoint(value),
                    Piece::Imm {
                        style: ImmStyle::Coprocessor,
                        ..
                    } => Value::CImmediate(value),
                    _ => Value::Immediate(value),
                };
                let operand = d.push(value, acc);
                if matches!(methods.get(index + 1), Some(Some(Shifter)))
                    && raw_imm(raw, index + 1) == Some(0)
                {
                    operand.shift = Some((1, 0));
                }
            }
        }
    }
    fixup(&mut d, name, layout);
    vector::finish(&mut d, layout, name, display);
    memory::finish(&mut d, raw, name, meta, layout, unsigned);
    if real.is_some() {
        d.prepend_real_system_alias(display);
    }
    d.finish_access();
    if display.alias && display.mnemonic == "ret" {
        d.read.push(Register::LR);
    }
    d
}
fn fixup(d: &mut Detail, name: &str, layout: &Layout) {
    let m = layout.mnemonic;
    if d.operands.len() == 3
        && (matches!(m, "ror" | "asr" | "lsr" | "lsl")
            && (layout.alias
                || name.starts_with("RORV")
                || name.starts_with("ASRV")
                || name.starts_with("LSRV")
                || name.starts_with("LSLV")))
    {
        let s = shift(m);
        let shift = match d.operands[2].value {
            Value::Register(r) => Some((s + 5, r.0 as u32)),
            Value::Immediate(n) => Some((s, n as u32)),
            _ => None,
        };
        if let Some(pair) = shift {
            d.operands.pop();
            d.operands[1].shift = Some(pair);
        }
    }
    if layout.alias && matches!(m, "sxtb" | "sxth" | "sxtw" | "uxtb" | "uxth") {
        if let Some(op) = d.operands.get_mut(1) {
            op.extender = ext(m);
        }
    }
    if layout.alias
        && m == "fmov"
        && !matches!(
            d.operands.last().map(|o| o.value),
            Some(Value::FloatingPoint(_))
        )
    {
        d.push(Value::FloatingPoint(0.0), Access::READ);
    }
    if !layout.alias && name.starts_with("FCMP") && name.ends_with("ri") {
        d.push(Value::Register(Register::XZR), Access::READ);
    }
}
