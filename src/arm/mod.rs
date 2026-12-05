//! Native AArch32 decoding in ARM and Thumb state, including scalar and vector instructions.
mod a32;
mod capstone5;
mod coprocessor;
mod ids;
mod mclass;
mod media;
pub use mclass::SystemRegister;
mod mve;
mod scalar_extensions;
mod security;
mod simd;
mod simd_immediate;
mod simd_memory;
mod softfail;
mod system;
mod thumb;
mod thumb2;
mod vector_lists;
mod vfp;
use crate::{Access, Backend, DecodeError, Endian, Flow, InstructionSize, StreamState};
pub use ids::{InstructionId, Register};
use std::fmt;
use InstructionId as Id;
use Register as R;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Arm,
    Thumb,
}
#[derive(Clone, Copy, Debug)]
pub struct Arm {
    pub mode: Mode,
    pub endian: Endian,
    pub mclass: bool,
    pub v8: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShiftKind {
    Lsl,
    Lsr,
    Asr,
    Ror,
    Rrx,
    Uxtw,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShiftAmount {
    Immediate(u8),
    Register(Register),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Shift {
    pub kind: ShiftKind,
    pub amount: ShiftAmount,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Memory {
    pub base: Register,
    pub index: Option<Register>,
    pub displacement: i32,
    /// Explicit SIMD memory alignment in bits, or zero if unspecified.
    pub alignment: u16,
    /// Subtract the index register, or preserve a negative zero immediate.
    pub subtract: bool,
    pub shift: Option<Shift>,
    pub post_index: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OperandValue {
    FloatingPoint(f64),
    CImmediate(i64),
    SystemRegister(SystemRegister),
    PImmediate(i64),
    Register(Register),
    Immediate(i64),
    Memory(Memory),
    RegisterList(u16),
    VectorList {
        first: R,
        count: u8,
        stride: u8,
        lane: Option<u8>,
        all_lanes: bool,
    },
    VectorElement {
        reg: R,
        lane: u8,
    },
    Condition(u8),
    SetEndian(Endian),
    StatusRegisterMask {
        register: R,
        mask: u8,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Operand {
    pub value: OperandValue,
    pub access: Access,
    pub shift: Option<Shift>,
}
/// Barrier option as encoded and its profile-specific symbolic spelling.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Barrier {
    pub option: u8,
    pub name: Option<&'static str>,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VectorPredicate {
    Then = 1,
    Else = 2,
}
#[derive(Debug, Clone)]
pub struct Instruction {
    pub address: u64,
    pub size: u8,
    pub id: Id,
    pub mode: Mode,
    pub condition: Option<u8>,
    /// Vector condition of this instruction inside a VPT/VPST block.
    pub vector_predicate: Option<VectorPredicate>,
    /// IT/VPT predicate-mask encoding from the public reference record.
    pub predicate_mask: Option<u8>,
    vector_predicable: bool,
    vpt_schedule: u8,
    preserve_thumb_predicates: bool,
    pub operands: Vec<Operand>,
    pub registers_read: Vec<Register>,
    pub registers_written: Vec<Register>,
    pub flow: Flow,
    pub target: Option<u64>,
    pub target_mode: Option<Mode>,
    pub updates_flags: bool,
    pub writeback: bool,
    /// The A32 LDM/STM S bit, printed as a register-list caret. With PC
    /// in a load list, it requests restoring the CPSR from the SPSR.
    pub user_mode_registers: bool,
    /// Interrupt mask for a CPS instruction, in A/I/F bit order.
    pub cps_flags: Option<u8>,
    pub barrier: Option<Barrier>,
    /// Status-register destination printed implicitly by an extended VMSR.
    pub implicit_status_destination: Option<Register>,
    mnemonic: String,
    base_bang: bool,
    decimal_immediates: bool,
    unsigned_immediate_mask: Option<u64>,
    zero_displacement: bool,
}
impl InstructionSize for Instruction {
    fn size(&self) -> usize {
        self.size as usize
    }
}
impl Instruction {
    /// Resolve a member of an Advanced SIMD register-list operand.
    pub fn vector_register(&self, first: R, stride: u8, n: u8) -> R {
        vector_register(self.id, first, stride, n)
    }
    pub fn mnemonic(&self) -> &str {
        &self.mnemonic
    }
    pub fn size(&self) -> usize {
        usize::from(self.size)
    }
    pub fn write_operands(&self, out: &mut impl fmt::Write) -> fmt::Result {
        if let Some(barrier) = self.barrier {
            return match barrier.name {
                Some(name) => out.write_str(name),
                None => write!(out, "#0x{:x}", barrier.option),
            };
        }
        if matches!(self.id, Id::PACBTI | Id::PAC | Id::AUT) && self.operands.is_empty() {
            return out.write_str("r12, lr, sp");
        }
        if self.id == Id::TSB {
            return out.write_str("csync");
        }
        if self.id == Id::VPT || (self.id == Id::VCMP && self.vector_predicable) {
            out.write_str(if self.condition == Some(2) {
                "cs"
            } else {
                CC[usize::from(self.condition.unwrap_or(14))]
            })?;
            out.write_str(", ")?;
        }
        if self.id == Id::IT {
            return out.write_str(CC[usize::from(self.condition.unwrap_or(14))]);
        }
        if let Some(mask) = self.cps_flags {
            out.write_str(["none", "f", "i", "if", "a", "af", "ai", "aif"][usize::from(mask)])?;
        }
        if let Some(r) = self.implicit_status_destination {
            write!(out, "{}, ", reg_name(r))?;
        }
        if self.mode == Mode::Arm
            && matches!(self.id, Id::SRSDA | Id::SRSDB | Id::SRSIA | Id::SRSIB)
        {
            out.write_str(if self.base_bang { "sp!, " } else { "sp, " })?;
        }
        let braced = matches!(self.id, Id::CLRM | Id::VSCCLRM);
        if braced {
            out.write_char('{')?;
        }
        for (i, op) in self.operands.iter().enumerate() {
            if i != 0 || self.cps_flags.is_some() {
                out.write_str(", ")?;
            }
            match op.value {
                OperandValue::Register(r) => {
                    out.write_str(if self.id == Id::VMRS && r == R::APSR_NZCV {
                        "APSR_nzcv"
                    } else {
                        reg_name(r)
                    })?;
                    if i == 0 && self.base_bang {
                        out.write_str("!")?;
                    }
                }
                OperandValue::Immediate(n) => {
                    if self.target.is_some() && i + 1 == self.operands.len() {
                        number(out, n as u64)?;
                    } else if let Some(mask) = self.unsigned_immediate_mask {
                        out.write_char('#')?;
                        number(out, n as u64 & mask)?;
                    } else if self.decimal_immediates && i + 2 >= self.operands.len() {
                        write!(out, "#{}", n as u32)?;
                    } else {
                        imm_text(out, n)?;
                    }
                }
                OperandValue::VectorElement { reg, lane } => {
                    write!(out, "{}[", reg_name(reg))?;
                    number(out, u64::from(lane))?;
                    out.write_char(']')?
                }
                OperandValue::VectorList {
                    first,
                    count,
                    stride,
                    lane,
                    all_lanes,
                } => {
                    out.write_char('{')?;
                    for n in 0..count {
                        let r = self.vector_register(first, stride, n);
                        if n != 0 {
                            out.write_str(", ")?;
                        }
                        out.write_str(reg_name(r))?;
                        if all_lanes {
                            out.write_str("[]")?;
                        } else if let Some(l) = lane {
                            write!(out, "[{l}]")?;
                        }
                    }
                    out.write_char('}')?;
                }
                OperandValue::RegisterList(bits) => {
                    out.write_char('{')?;
                    let mut first = true;
                    for n in 0..16 {
                        if bits & (1 << n) != 0 {
                            if !first {
                                out.write_str(", ")?;
                            }
                            out.write_str(reg_name(gpr(n)))?;
                            first = false;
                        }
                    }
                    out.write_char('}')?;
                    if self.user_mode_registers {
                        out.write_str(" ^")?;
                    }
                }
                OperandValue::Memory(mem)
                    if matches!(self.id, Id::RFEDA | Id::RFEIA | Id::RFEDB | Id::RFEIB) =>
                {
                    if matches!(mem.base, R::CPSR | R::APSR | R::FPCXTNS | R::APSR_NZCV) {
                        write!(out, "#{}", mem.base.0)?;
                    } else {
                        out.write_str(reg_name(mem.base))?;
                    }
                    if self.writeback {
                        out.write_char('!')?;
                    }
                }
                OperandValue::Memory(mem) => {
                    write!(out, "[{}", reg_name(mem.base))?;
                    if mem.alignment != 0 {
                        out.write_char(':')?;
                        number(out, u64::from(mem.alignment))?;
                    }
                    if matches!(
                        self.operands.first().map(|op| op.value),
                        Some(OperandValue::VectorList { .. })
                    ) {
                        if let Some(index) = mem.index {
                            write!(out, "], {}", reg_name(index))?;
                            continue;
                        }
                    }
                    if mem.post_index {
                        out.write_char(']')?;
                        if coprocessor::option_operand(self.id, true, self.writeback) {
                            out.write_str(", {")?;
                            number(out, mem.displacement as u64)?;
                            out.write_char('}')?;
                            continue;
                        }
                    }
                    if let Some(r) = mem.index {
                        write!(
                            out,
                            ", {}{}",
                            if mem.subtract { "-" } else { "" },
                            reg_name(r)
                        )?;
                        if let Some(s) = mem.shift {
                            write!(out, ", {s}")?;
                        }
                    } else if mem.displacement != 0
                        || mem.post_index
                        || mem.subtract
                        || self.zero_displacement
                        || (self.writeback && coprocessor::is_transfer(self.id))
                    {
                        out.write_str(", ")?;
                        if mem.subtract && mem.displacement == 0 {
                            out.write_str("#-0")?;
                        } else {
                            imm_text(out, mem.displacement.into())?;
                        }
                    }
                    if !mem.post_index {
                        out.write_char(']')?;
                        if self.writeback {
                            out.write_char('!')?;
                        }
                    }
                }
                OperandValue::FloatingPoint(v) => vfp::write_float(out, v)?,
                OperandValue::CImmediate(c) => write!(out, "c{c}")?,
                OperandValue::PImmediate(p) => write!(out, "p{p}")?,
                OperandValue::SystemRegister(r) => {
                    if let Some(name) = r.name {
                        out.write_str(name)?;
                    } else {
                        number(out, u64::from(r.sysm))?;
                    }
                }
                OperandValue::StatusRegisterMask { register, mask } => {
                    out.write_str(reg_name(register))?;
                    out.write_char('_')?;
                    if register == R::APSR {
                        out.write_str(match mask {
                            4 => "g",
                            8 => "nzcvq",
                            _ => "nzcvqg",
                        })?;
                    } else {
                        for (bit, letter) in [(8, 'f'), (4, 's'), (2, 'x'), (1, 'c')] {
                            if mask & bit != 0 {
                                out.write_char(letter)?;
                            }
                        }
                    }
                }
                OperandValue::SetEndian(endian) => {
                    out.write_str(if endian == Endian::Big { "be" } else { "le" })?
                }
                OperandValue::Condition(c) => out.write_str(CC[c as usize])?,
            }
            // MOV's named A32 shift aliases expose the count as a separate operand.
            if let Some(shift) = op
                .shift
                .filter(|_| self.id != Id::MOV || self.mode != Mode::Arm)
            {
                out.write_str(", ")?;
                shift.write(
                    out,
                    matches!(self.id, Id::PKHBT | Id::PKHTB | Id::SSAT | Id::USAT),
                )?;
            }
        }
        if braced {
            out.write_char('}')?;
        }
        if scalar_extensions::is_select(self.id) {
            let flipped = self.operands.len() < 3;
            let cc = self.condition.expect("conditional select") ^ u8::from(flipped);
            write!(out, ", {}", CC[cc as usize])?;
        }
        Ok(())
    }
    fn new(ctx: Ctx, id: Id, name: &str, operands: Vec<Operand>) -> Self {
        let mut s = Self {
            address: ctx.address,
            size: ctx.size,
            id,
            mode: ctx.mode,
            condition: ctx.cc,
            vector_predicate: None,
            predicate_mask: None,
            vector_predicable: false,
            vpt_schedule: 0,
            preserve_thumb_predicates: false,
            operands,
            registers_read: vec![],
            registers_written: vec![],
            flow: Flow::Next,
            target: None,
            target_mode: None,
            updates_flags: false,
            writeback: false,
            user_mode_registers: false,
            cps_flags: None,
            barrier: None,
            implicit_status_destination: None,
            mnemonic: name.into(),
            base_bang: false,
            decimal_immediates: false,
            unsigned_immediate_mask: None,
            zero_displacement: false,
        };
        if ctx
            .cc
            .is_some_and(|cc| cc < 14 && !(cc == 2 && id == Id::VPT))
        {
            s.read(R::CPSR);
        }
        s
    }
    fn read(&mut self, r: R) {
        add(&mut self.registers_read, r);
    }
    fn write(&mut self, r: R) {
        add(&mut self.registers_written, r);
    }
    fn flags(&mut self, show_s: bool) {
        self.updates_flags = true;
        self.write(R::CPSR);
        if show_s {
            self.mnemonic.push('s');
        }
    }
    fn branch(&mut self, flow: Flow, target: Option<u64>, mode: Option<Mode>) {
        self.target = target;
        self.target_mode = mode;
        self.flow = flow;
        if flow == Flow::Call {
            self.read(R::SP);
            self.write(R::LR);
        }
    }
    fn resolve(mut self, wide: bool) -> Self {
        if self.id == Id::SVC {
            self.read(R::SP);
        }
        if !(scalar_extensions::is_select(self.id)
            || matches!(self.id, Id::IT | Id::VPT)
            || self.id == Id::VCMP && self.vector_predicable)
        {
            if let Some(c) = self.condition.filter(|c| *c != 14) {
                let pos = self.mnemonic.find('.').unwrap_or(self.mnemonic.len());
                self.mnemonic.insert_str(pos, CC[c as usize]);
            }
        }
        if wide {
            self.mnemonic.push_str(".w");
        }
        for i in 0..self.operands.len() {
            let op = self.operands[i];
            let id = self.id;
            let mut record = |r: R| {
                if op.access.reads() {
                    self.read(r);
                }
                if op.access.writes() {
                    self.write(r);
                }
            };
            match op.value {
                OperandValue::Register(r) | OperandValue::VectorElement { reg: r, .. } => record(r),
                OperandValue::VectorList {
                    first,
                    count,
                    stride,
                    ..
                } => {
                    for n in 0..count {
                        record(vector_register(id, first, stride, n));
                    }
                }
                OperandValue::RegisterList(bits) => {
                    for n in 0..16 {
                        if bits & (1 << n) != 0 {
                            record(gpr(n));
                        }
                    }
                }
                OperandValue::Memory(mem) => {
                    self.read(mem.base);
                    if self.writeback {
                        self.write(mem.base);
                    }
                    if let Some(r) = mem.index {
                        self.read(r);
                    }
                }
                _ => {}
            }
        }
        if self.flow == Flow::Next && self.registers_written.contains(&R::PC) {
            self.flow = if self.condition.is_some() {
                Flow::Conditional
            } else {
                Flow::Jump
            };
        }
        self
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic())?;
        if !self.operands.is_empty()
            || matches!(self.id, Id::IT | Id::TSB | Id::PACBTI | Id::PAC | Id::AUT)
            || self.barrier.is_some()
            || self.cps_flags.is_some()
        {
            f.write_str(" ")?;
            self.write_operands(f)?;
        }
        Ok(())
    }
}
impl fmt::Display for Shift {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write(f, false)
    }
}
impl Shift {
    fn write(&self, out: &mut impl fmt::Write, compact_hex: bool) -> fmt::Result {
        use ShiftKind::*;
        let s = match self.kind {
            Lsl => "lsl",
            Lsr => "lsr",
            Asr => "asr",
            Ror => "ror",
            Rrx => "rrx",
            Uxtw => "uxtw",
        };
        out.write_str(s)?;
        if self.kind != Rrx {
            match self.amount {
                ShiftAmount::Immediate(n) if compact_hex => {
                    out.write_str(" #")?;
                    number(out, n.into())?;
                }
                ShiftAmount::Immediate(n) => write!(out, " #{n}")?,
                ShiftAmount::Register(r) => write!(out, " {}", reg_name(r))?,
            }
        }
        Ok(())
    }
}
const CC: [&str; 16] = [
    "eq", "ne", "hs", "lo", "mi", "pl", "vs", "vc", "hi", "ls", "ge", "lt", "gt", "le", "al",
    "<und>",
];
fn number(out: &mut impl fmt::Write, n: u64) -> fmt::Result {
    if n > 9 {
        write!(out, "0x{n:x}")
    } else {
        write!(out, "{n}")
    }
}
fn imm_text(out: &mut impl fmt::Write, n: i64) -> fmt::Result {
    out.write_str(if n < 0 { "#-" } else { "#" })?;
    number(out, n.unsigned_abs())
}
fn vector_register(id: Id, first: R, stride: u8, n: u8) -> R {
    let offset = first
        .0
        .wrapping_sub(R::D0.0)
        .wrapping_add(u16::from(stride) * u16::from(n));
    let wrap = matches!(id, Id::VLD3 | Id::VLD4 | Id::VST3 | Id::VST4);
    R(R::D0
        .0
        .wrapping_add(if wrap { offset % 32 } else { offset }))
}
fn reg_name(r: R) -> &'static str {
    r.asm_name().unwrap_or("?")
}
fn add(rs: &mut Vec<R>, r: R) {
    if !rs.contains(&r) {
        rs.push(r)
    }
}
fn gpr(n: u32) -> R {
    match n & 15 {
        13 => R::SP,
        14 => R::LR,
        15 => R::PC,
        n => R(R::R0.0 + n as u16),
    }
}
fn reg(n: u32, access: Access) -> Operand {
    Operand {
        value: OperandValue::Register(gpr(n)),
        access,
        shift: None,
    }
}
fn imm(n: impl Into<i64>) -> Operand {
    Operand {
        value: OperandValue::Immediate(n.into()),
        access: Access::READ,
        shift: None,
    }
}
fn list(bits: u16, access: Access) -> Operand {
    Operand {
        value: OperandValue::RegisterList(bits),
        access,
        shift: None,
    }
}
fn memory(base: u32, index: Option<u32>, disp: i32, post: bool, access: Access) -> Operand {
    Operand {
        value: OperandValue::Memory(Memory {
            base: gpr(base),
            index: index.map(gpr),
            displacement: disp,
            alignment: 0,
            subtract: false,
            shift: None,
            post_index: post,
        }),
        access,
        shift: None,
    }
}
fn signed(value: u32, width: u32) -> i32 {
    ((value << (32 - width)) as i32) >> (32 - width)
}
fn relative(base: u64, disp: i32) -> u64 {
    u64::from((base as u32).wrapping_add_signed(disp))
}
fn shifted(kind: u32, n: u32) -> Option<Shift> {
    let k = match kind & 3 {
        0 if n == 0 => return None,
        0 => ShiftKind::Lsl,
        1 => ShiftKind::Lsr,
        2 => ShiftKind::Asr,
        _ if n == 0 => ShiftKind::Rrx,
        _ => ShiftKind::Ror,
    };
    Some(Shift {
        kind: k,
        amount: ShiftAmount::Immediate(if n == 0 && matches!(k, ShiftKind::Lsr | ShiftKind::Asr) {
            32
        } else {
            n as u8
        }),
    })
}
#[derive(Clone, Copy)]
struct Ctx {
    capstone5: bool,
    address: u64,
    size: u8,
    mode: Mode,
    cc: Option<u8>,
    mclass: bool,
    v8: bool,
}
impl Ctx {
    fn instruction(self, id: Id, mnem: &str, args: Vec<Operand>) -> Instruction {
        Instruction::new(self, id, mnem, args)
    }
    fn invalid(self) -> DecodeError {
        DecodeError::Invalid {
            address: self.address,
        }
    }
    fn unsupported(self, family: &'static str) -> DecodeError {
        DecodeError::Unsupported {
            address: self.address,
            opcode: family,
        }
    }
    fn jump(self) -> Flow {
        if self.cc.is_some() {
            Flow::Conditional
        } else {
            Flow::Jump
        }
    }
    fn direct(
        self,
        kind: Id,
        name: &str,
        base: u64,
        offset: i32,
        target_mode: Mode,
    ) -> Instruction {
        let target = relative(base, offset);
        let mut i = self.instruction(kind, name, vec![imm(target as i64)]);
        i.branch(
            if kind == Id::B {
                self.jump()
            } else {
                Flow::Call
            },
            Some(target),
            Some(target_mode),
        );
        i
    }
    fn exchange(self, n: u32, link: bool) -> Instruction {
        let id = if link { Id::BLX } else { Id::BX };
        let mut i = self.instruction(
            id,
            if link { "blx" } else { "bx" },
            vec![reg(n, Access::READ)],
        );
        let target = (n == 15)
            .then(|| relative(self.address, if self.mode == Mode::Thumb { 4 } else { 8 }) & !3);
        i.branch(
            if link {
                Flow::Call
            } else if n == 14 && self.cc.is_none() {
                Flow::Return
            } else {
                self.jump()
            },
            target,
            target.map(|_| Mode::Arm),
        );
        i
    }
}
impl Arm {
    pub fn new(mode: Mode, endian: Endian) -> Self {
        Self {
            mode,
            endian,
            mclass: false,
            v8: false,
        }
    }
    pub fn with_mclass(mut self, enabled: bool) -> Self {
        self.mclass = enabled;
        self
    }
    pub fn with_v8(mut self, enabled: bool) -> Self {
        self.v8 = enabled;
        self
    }
    fn half(self, bytes: &[u8], i: usize) -> u16 {
        let arr = [bytes[i], bytes[i + 1]];
        match self.endian {
            Endian::Little => u16::from_le_bytes(arr),
            Endian::Big => u16::from_be_bytes(arr),
        }
    }
    pub fn decode_with_state(
        &self,
        bytes: &[u8],
        address: u64,
        state: &mut StreamState,
    ) -> Result<Instruction, DecodeError> {
        self.decode_profile(bytes, address, state, false)
    }

    /// Decode using the legacy ARM encoding choices needed by the Capstone 5 adapter.
    #[cfg(feature = "capstone5")]
    pub fn decode_capstone5_with_state(
        &self,
        bytes: &[u8],
        address: u64,
        state: &mut StreamState,
    ) -> Result<Instruction, DecodeError> {
        self.decode_profile(bytes, address, state, true)
    }

    fn decode_profile(
        &self,
        bytes: &[u8],
        address: u64,
        state: &mut StreamState,
        capstone5: bool,
    ) -> Result<Instruction, DecodeError> {
        let short = |needed| DecodeError::Truncated {
            address,
            needed,
            available: bytes.len(),
        };
        match self.mode {
            Mode::Arm => {
                let b = *bytes.first_chunk::<4>().ok_or_else(|| short(4))?;
                let w = match self.endian {
                    Endian::Little => u32::from_le_bytes(b),
                    Endian::Big => u32::from_be_bytes(b),
                };
                let cc = (w >> 28) as u8;
                let ctx = Ctx {
                    address,
                    size: 4,
                    mode: self.mode,
                    capstone5,
                    mclass: self.mclass,
                    v8: self.v8,
                    cc: (cc < 14).then_some(cc),
                };
                let decoded = a32::decode(ctx, w).or_else(|e| softfail::retry(ctx, w, None, e));
                let decoded = if capstone5 {
                    capstone5::a32(ctx, w, decoded)
                } else {
                    decoded
                };
                match decoded {
                    Err(DecodeError::Unsupported { .. }) if !simd::arm_allocated(ctx, w) => {
                        Err(ctx.invalid())
                    }
                    result => result,
                }
            }
            Mode::Thumb => {
                if bytes.len() < 2 {
                    return Err(short(2));
                }
                let h = u32::from(self.half(bytes, 0));
                let wide = h >> 11 >= 0b11101;
                if wide && bytes.len() < 4 {
                    return Err(short(4));
                }
                let contiguous = state.thumb_next.is_none_or(|next| next == address);
                let it = if contiguous { state.thumb_it } else { 0 };
                let mut vpt = if contiguous { state.thumb_vpt } else { 0 };
                let ctx = Ctx {
                    address,
                    size: if wide { 4 } else { 2 },
                    mode: self.mode,
                    capstone5,
                    mclass: self.mclass,
                    v8: self.v8,
                    cc: (it != 0).then_some(it >> 4),
                };
                let mut i = if wide {
                    let second = u32::from(self.half(bytes, 2));
                    let w = (h << 16) | second;
                    let vector_slot = (it == 0 && vpt != 0).then_some((vpt & 3) as u8);
                    let (h, second) = if capstone5 {
                        capstone5::thumb_fields(h, second)
                    } else {
                        (h, second)
                    };
                    let decoded = thumb2::decode(ctx, h, second, vector_slot)
                        .or_else(|e| softfail::retry(ctx, w, vector_slot, e))
                        .or_else(|e| {
                            if capstone5 {
                                capstone5::thumb_fallback(ctx, w).ok_or(e)
                            } else {
                                Err(e)
                            }
                        });
                    match if capstone5 {
                        capstone5::wide(ctx, w, decoded)
                    } else {
                        decoded
                    } {
                        Err(DecodeError::Unsupported { .. }) if !simd::thumb_allocated(ctx, w) => {
                            Err(ctx.invalid())
                        }
                        result => result,
                    }
                } else if capstone5 {
                    capstone5::thumb(ctx, h).map_or_else(|| thumb::decode(ctx, h), Ok)
                } else {
                    thumb::decode(ctx, h)
                }?;
                state.thumb_it = if i.id == Id::IT {
                    it_encoding(h)
                } else if i.preserve_thumb_predicates {
                    it
                } else {
                    advance(it)
                };
                // Opcodes with an encoded scalar condition return before the
                // upstream Thumb predicate pass when outside an IT block.
                let encoded_predicate = matches!(
                    i.id,
                    Id::CBZ
                        | Id::CBNZ
                        | Id::CPS
                        | Id::CSEL
                        | Id::CSINC
                        | Id::CSINV
                        | Id::CSNEG
                        | Id::SETEND
                        | Id::MOVS
                ) || (i.id == Id::B && i.condition.is_some());
                if it == 0 && vpt != 0 && !encoded_predicate && !i.preserve_thumb_predicates {
                    if i.vector_predicable {
                        let then = vpt & 3 == 1;
                        i.vector_predicate = Some(if then {
                            VectorPredicate::Then
                        } else {
                            VectorPredicate::Else
                        });
                        let pos = i.mnemonic.find('.').unwrap_or(i.mnemonic.len());
                        i.mnemonic.insert(pos, if then { 't' } else { 'e' });
                    }
                    vpt >>= 2;
                }
                if i.vpt_schedule != 0 {
                    // Nested VPT is architecturally unpredictable. The reference
                    // pushes new predicates into its existing eight-slot stack.
                    let slots = (8 - i.vpt_schedule.leading_zeros()).div_ceil(2);
                    for n in (0..slots).rev() {
                        if vpt >> 14 != 0 {
                            vpt = 0;
                        }
                        vpt = (vpt << 2) | u16::from((i.vpt_schedule >> (2 * n)) & 3);
                    }
                }
                state.thumb_vpt = vpt;
                state.thumb_next = (state.thumb_it != 0 || vpt != 0)
                    .then_some(address.wrapping_add(u64::from(i.size)));
                Ok(i)
            }
        }
    }
}
fn it_encoding(h: u32) -> u8 {
    let condition = ((h >> 4) & 15).min(14);
    ((condition << 4) | (h & 15)) as u8
}
fn advance(it: u8) -> u8 {
    if it & 7 == 0 {
        0
    } else {
        (it & 0xe0) | ((it << 1) & 0x1f)
    }
}
impl Backend for Arm {
    type Record = Instruction;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Instruction, DecodeError> {
        self.decode_with_state(bytes, address, &mut StreamState::default())
    }
    fn decode_next(
        &self,
        bytes: &[u8],
        address: u64,
        state: &mut StreamState,
    ) -> Result<Instruction, DecodeError> {
        self.decode_with_state(bytes, address, state)
    }
}
const RD: Access = Access::READ;
const WR: Access = Access::WRITE;
const RW: Access = Access::READ_WRITE;
fn xfer(
    c: Ctx,
    id: Id,
    n: &str,
    rt: u32,
    addr: Operand,
    load: bool,
    writeback: bool,
) -> Instruction {
    let mut i = c.instruction(id, n, vec![reg(rt, if load { WR } else { RD }), addr]);
    i.writeback = writeback;
    i
}
fn block(
    c: Ctx,
    id: Id,
    name: &str,
    base: u32,
    mask: u16,
    load: bool,
    wb: bool,
) -> Result<Instruction, DecodeError> {
    let stack = matches!(name, "push" | "pop");
    if mask == 0 {
        return Err(c.invalid());
    }
    let mut ops = vec![];
    if !stack {
        ops.push(reg(base, if wb { RW } else { RD }));
    }
    ops.push(list(mask, if load { WR } else { RD }));
    let mut i = c.instruction(id, name, ops);
    i.writeback = wb;
    i.base_bang = wb && !stack;
    if stack && (c.mode == Mode::Thumb || c.cc.is_none()) {
        i.read(R::SP);
        i.write(R::SP);
    }
    if load && mask & 0x8000 != 0 {
        i.flow = if c.cc.is_some() {
            Flow::Conditional
        } else if stack {
            Flow::Return
        } else {
            Flow::Jump
        };
    }
    Ok(i)
}
