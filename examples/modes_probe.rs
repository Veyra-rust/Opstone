//! Read one or stream requests for the reference comparison in tools/modes.
use opstone::{arm, x86, Backend, DecodeError, Endian, Flow};
use std::error::Error;
use std::io::{self, BufRead, Write};

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn optional_str(name: Option<&str>) -> String {
    name.map_or_else(|| "null".into(), quote)
}

fn optional<T: std::fmt::Display>(value: Option<T>) -> String {
    value.map_or_else(|| "null".into(), |x| x.to_string())
}

fn regs<'a>(names: impl Iterator<Item = Option<&'a str>>) -> String {
    let mut values: Vec<_> = names.map(optional_str).collect();
    values.sort_unstable();
    values.dedup();
    format!("[{}]", values.join(","))
}

fn flow_name(flow: Flow) -> &'static str {
    match flow {
        Flow::Next => "next",
        Flow::Jump => "jump",
        Flow::Conditional => "conditional",
        Flow::Call => "call",
        Flow::Return => "return",
        Flow::Stop => "stop",
    }
}

fn arm_reg(r: arm::Register) -> Option<&'static str> {
    Some(match r.name()? {
        "r13" => "sp",
        "r14" => "lr",
        "r15" => "pc",
        "sb" => "r9",
        "sl" => "r10",
        "fp" => "r11",
        "ip" => "r12",
        other => other,
    })
}

fn arm_shift(shift: Option<arm::Shift>) -> String {
    let Some(s) = shift else { return "null".into() };
    let name = match s.kind {
        arm::ShiftKind::Lsl => "lsl",
        arm::ShiftKind::Lsr => "lsr",
        arm::ShiftKind::Asr => "asr",
        arm::ShiftKind::Ror => "ror",
        arm::ShiftKind::Rrx => "rrx",
        arm::ShiftKind::Uxtw => "uxtw",
    };
    let amount = match s.amount {
        arm::ShiftAmount::Immediate(n) => n.to_string(),
        arm::ShiftAmount::Register(r) => optional_str(arm_reg(r)),
    };
    format!(r#"["{name}",{amount}]"#)
}

fn arm_record(i: arm::Instruction) -> String {
    use arm::OperandValue::*;
    let mut ops = Vec::new();
    for op in &i.operands {
        let access = op.access.0;
        let mut shift = arm_shift(op.shift);
        let (kind, value) = match op.value {
            Register(r) => ("reg", optional_str(arm_reg(r))),
            SystemRegister(r) => (
                if r.banked { "special-20" } else { "special-19" },
                format!(
                    r#"{{"raw":{},"psr_bits":0,"sysm":{},"mask":{}}}"#,
                    r.encoding, r.sysm, r.mask
                ),
            ),
            StatusRegisterMask { register, mask } => {
                let (kind, raw, psr) = match register {
                    arm::Register::APSR => ("special-19", u32::from(mask) << 8, 0),
                    arm::Register::CPSR => ("special-22", 3, u32::from(mask) << 4),
                    arm::Register::SPSR => ("special-21", 17, u32::from(mask)),
                    _ => unreachable!("unrecognized status register"),
                };
                (
                    kind,
                    format!(r#"{{"raw":{raw},"psr_bits":{psr},"sysm":65535,"mask":{mask}}}"#),
                )
            }
            VectorElement { reg, lane } => {
                ops.push(format!(
                    r#"{{"kind":"reg","value":{},"access":{access},"shift":null,"lane":{lane}}}"#,
                    optional_str(arm_reg(reg))
                ));
                continue;
            }
            VectorList {
                first,
                count,
                stride,
                lane,
                ..
            } => {
                let lane = lane.map_or(String::new(), |n| format!(r#","lane":{n}"#));
                for n in 0..count {
                    let r = i.vector_register(first, stride, n);
                    ops.push(format!(
                        r#"{{"kind":"reg","value":{},"access":{access},"shift":null{lane}}}"#,
                        optional_str(arm_reg(r))
                    ));
                }
                continue;
            }
            CImmediate(n) => ("cimm", n.to_string()),
            PImmediate(n) => ("pimm", n.to_string()),
            FloatingPoint(n) => ("fp", n.to_string()),
            Immediate(n) => ("imm", n.to_string()),
            SetEndian(endian) => (
                "setend",
                (if endian == Endian::Big { 1 } else { 2 }).to_string(),
            ),
            Condition(n) => ("condition", n.to_string()),
            RegisterList(mask) => {
                const NAMES: [&str; 16] = [
                    "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11",
                    "r12", "sp", "lr", "pc",
                ];
                for (bit, name) in NAMES.iter().enumerate() {
                    if mask & (1 << bit) != 0 {
                        ops.push(format!(
                            r#"{{"kind":"reg","value":"{name}","access":{access},"shift":null}}"#
                        ));
                    }
                }
                continue;
            }
            Memory(m) => {
                shift = arm_shift(m.shift.or(op.shift));
                (
                    "mem",
                    format!(
                        r#"{{"base":{},"index":{},"subtract":{},"disp":{},"post":{},"align":{}}}"#,
                        optional_str(arm_reg(m.base)),
                        optional_str(m.index.and_then(arm_reg)),
                        m.subtract && m.index.is_some(),
                        m.displacement,
                        m.post_index,
                        m.alignment
                    ),
                )
            }
        };
        ops.push(format!(
            r#"{{"kind":"{kind}","value":{value},"access":{access},"shift":{shift}}}"#
        ));
    }
    format!(
        r#"{{"id":{},"size":{},"text":{},"operands":[{}],"read":{},"write":{},"flow":"{}","target":{},"flags":{},"condition":{},"writeback":{},"cps_flags":{},"barrier":{},"vector_predicate":{},"predicate_mask":{}}}"#,
        i.id.0,
        i.size,
        quote(&i.to_string()),
        ops.join(","),
        regs(i.registers_read.iter().copied().map(arm_reg)),
        regs(i.registers_written.iter().copied().map(arm_reg)),
        flow_name(i.flow),
        optional(i.target),
        i.updates_flags,
        optional(i.condition),
        i.writeback,
        optional(i.cps_flags),
        optional(i.barrier.map(|b| b.option)),
        optional(i.vector_predicate.map(|v| v as u8)),
        optional(i.predicate_mask)
    )
}

fn x86_record(i: x86::Instruction, mode: x86::Mode, syntax: x86::Syntax) -> String {
    let name = |r: x86::Register| r.name_in(mode);
    let mut ops = Vec::new();
    let view = i.display_with(syntax);
    let (read, written) = view.registers_access();
    for op in view.operands() {
        let (kind, value) = match op.value {
            x86::OperandValue::Register(r) => ("reg", optional_str(name(r))),
            x86::OperandValue::Immediate(n) => ("imm", n.to_string()),
            x86::OperandValue::Memory(m) => (
                "mem",
                format!(
                    r#"{{"base":{},"index":{},"scale":{},"disp":{},"segment":{}}}"#,
                    optional_str(m.base.and_then(name)),
                    optional_str(m.index.and_then(name)),
                    m.scale,
                    m.displacement,
                    optional_str(m.segment.and_then(name))
                ),
            ),
        };
        ops.push(format!(
            r#"{{"kind":"{kind}","value":{value},"width":{},"access":{},"broadcast":{},"zeroing":{}}}"#,
            op.width, op.access.0, optional(op.broadcast), op.zero_masking
        ));
    }
    let e = i.encoding;
    let encoding = format!(
        r#"{{"prefix":{:?},"opcode":{:?},"rex":{},"modrm":{},"sib":{},"sib_base":{},"sib_index":{},"sib_scale":{},"disp":{},"modrm_offset":{},"disp_offset":{},"disp_size":{},"imm_offset":{},"imm_size":{},"eflags":{},"avx_cc":{},"xop_cc":{}}}"#,
        e.prefix,
        e.opcode,
        e.rex,
        e.modrm,
        e.sib,
        optional_str(e.sib_base.and_then(name)),
        optional_str(e.sib_index.and_then(name)),
        e.sib_scale,
        e.displacement,
        e.modrm_offset,
        e.disp_offset,
        e.disp_size,
        e.imm_offset,
        e.imm_size,
        e.flags,
        e.avx_cc,
        e.xop_cc
    );
    format!(
        r#"{{"id":{},"size":{},"text":{},"operands":[{}],"read":{},"write":{},"flow":"{}","target":{},"flags":{},"sae":{},"rounding":{},"encoding":{encoding}}}"#,
        i.id.0,
        i.size,
        quote(&view.to_string()),
        ops.join(","),
        regs(read.iter().copied().map(name)),
        regs(written.iter().copied().map(name)),
        flow_name(i.flow),
        optional(i.target),
        i.updates_flags,
        view.suppress_all_exceptions(),
        optional(i.rounding.map(|m| m as u8))
    )
}

fn response<B: Backend>(
    arch: B,
    bytes: &[u8],
    addr: u64,
    stream: bool,
    render: impl Fn(B::Record) -> String,
) -> String {
    let record = |result| match result {
        Ok(i) => render(i),
        Err(e) => format!(
            r#"{{"error":"{}"}}"#,
            match e {
                DecodeError::Unsupported { .. } => "unsupported",
                DecodeError::Truncated { .. } => "truncated",
                DecodeError::Invalid { .. } => "invalid",
            }
        ),
    };
    if stream {
        let items: Vec<_> = arch.instructions(bytes, addr).map(record).collect();
        format!("[{}]", items.join(","))
    } else {
        record(arch.decode_one(bytes, addr))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line?;
        let fields: Vec<_> = line.split_whitespace().collect();
        let [op, mode, pc, hex] = fields.as_slice() else {
            return Err("expected operation, mode, PC and bytes".into());
        };
        let stream = match *op {
            "stream" => true,
            "one" => false,
            _ => return Err("unknown operation".into()),
        };
        let addr = u64::from_str_radix(pc, 16)?;
        let mut bytes = Vec::new();
        if *hex != "-" {
            if !hex.is_ascii() || hex.len() % 2 != 0 {
                return Err("invalid hex input".into());
            }
            for off in (0..hex.len()).step_by(2) {
                bytes.push(u8::from_str_radix(&hex[off..off + 2], 16)?);
            }
        }
        let mut parts = mode.split('+');
        let mode = parts.next().ok_or("empty mode")?;
        let flags: Vec<_> = parts.collect();
        let row = match mode {
            "arm" | "armbe" | "thumb" | "thumbbe" => {
                let m = if mode.starts_with("thumb") {
                    arm::Mode::Thumb
                } else {
                    arm::Mode::Arm
                };
                let endian = if mode.ends_with("be") {
                    Endian::Big
                } else {
                    Endian::Little
                };
                let arm = arm::Arm::new(m, endian)
                    .with_mclass(flags.contains(&"mclass"))
                    .with_v8(flags.contains(&"v8"));
                response(arm, &bytes, addr, stream, arm_record)
            }
            "x16" | "x32" | "x64" => {
                let m = match mode {
                    "x16" => x86::Mode::X16,
                    "x32" => x86::Mode::X32,
                    _ => x86::Mode::X64,
                };
                let syntax = if flags.contains(&"att") {
                    x86::Syntax::Att
                } else {
                    x86::Syntax::Intel
                };
                response(x86::X86::new(m), &bytes, addr, stream, |i| {
                    x86_record(i, m, syntax)
                })
            }
            _ => return Err("unknown architecture mode".into()),
        };
        writeln!(out, "{row}")?;
    }
    out.flush()?;
    Ok(())
}
