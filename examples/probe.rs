//! Line-oriented differential oracle and separate in-process release benchmark.
use opstone::aarch64::{Endian, Operand, OperandValue, Register};
use opstone::{arm, x86, AArch64, Arm, Backend, DecodeError, Instruction, X86};
use std::env;
use std::error::Error;
use std::fmt::Write as _;
use std::hint::black_box;
use std::io::{self, BufRead, Write};
use std::time::Instant;

fn quote(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ch if ch.is_control() => write!(out, "\\u{:04x}", ch as u32).unwrap(),
            ch => out.push(ch),
        }
    }
    out.push('"');
}

fn regs(out: &mut String, registers: &[Register]) {
    out.push('[');
    for (i, reg) in registers.iter().enumerate() {
        if i != 0 {
            out.push(',');
        }
        write!(out, "{}", reg.0).unwrap();
    }
    out.push(']');
}

fn operand(out: &mut String, op: &Operand) {
    let id = |r: Option<Register>| r.map_or(0, |r| r.0);
    let kind = match op.value {
        OperandValue::Invalid => 0,
        OperandValue::Register(_) => 1,
        OperandValue::Immediate(_) => 2,
        OperandValue::FloatingPoint(_) => 3,
        OperandValue::CImmediate(_) => 16,
        OperandValue::Matrix { .. } => 35,
        OperandValue::ImmediateRange { .. } => 36,
        OperandValue::System { kind, .. } => kind,
        OperandValue::Predicate { .. } => 44,
        OperandValue::Memory(_) => 128,
    };
    write!(out, r#"{{"type":{kind},"value":"#).unwrap();
    match op.value {
        OperandValue::Invalid => write!(out, "null"),
        OperandValue::Register(r) => write!(out, "{}", r.0),
        OperandValue::Immediate(n) | OperandValue::CImmediate(n) => write!(out, "{n}"),
        OperandValue::FloatingPoint(f) => write!(out, "{f}"),
        OperandValue::Memory(mem) => write!(
            out,
            "[{},{},{}]",
            id(mem.base),
            id(mem.index),
            mem.displacement
        ),
        OperandValue::System { subtype, value, .. } => write!(out, "[{subtype},{value}]"),
        OperandValue::Predicate {
            reg,
            vector_select,
            index,
        } => write!(out, "[{},{},{index}]", reg.0, id(vector_select)),
        OperandValue::ImmediateRange { first, offset } => write!(out, "[{first},{offset}]"),
        OperandValue::Matrix {
            kind,
            tile,
            slice,
            offset,
            end,
            vertical,
        } => {
            write!(
                out,
                "[{kind},{},{},{vertical},{},",
                tile.0,
                id(slice),
                end.is_some()
            )
            .unwrap();
            match end {
                None => write!(out, "{offset}]"),
                Some(end) => write!(out, "[{offset},{end}]]"),
            }
        }
    }
    .unwrap();
    let (shift, amount) = op.shift.unwrap_or((0, 0));
    write!(out, r#","access":{},"shift":[{shift},{amount}],"ext":{},"vas":{},"lane":{},"vreg":{},"list":{}}}"#,
        op.access.0, op.extender.unwrap_or(0), op.arrangement, op.lane.unwrap_or(-1),
        op.vector_register, op.list_member).unwrap();
}

fn record(out: &mut String, insn: &Instruction) {
    write!(
        out,
        r#"{{"id":{},"size":{},"alias_id":"#,
        insn.id.0,
        insn.size()
    )
    .unwrap();
    if let Some(alias) = insn.alias_id {
        write!(out, "{}", alias.0).unwrap();
    } else {
        out.push_str("null");
    }
    out.push_str(r#","mnemonic":"#);
    quote(out, insn.mnemonic());
    out.push_str(r#","op_str":"#);
    let mut op_str = String::new();
    insn.write_operands(&mut op_str).unwrap();
    quote(out, &op_str);
    out.push_str(r#","operands":["#);
    for (i, op) in insn.operands.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        operand(out, op);
    }
    out.push_str(r#"],"read":"#);
    regs(out, &insn.registers_read);
    out.push_str(r#","write":"#);
    regs(out, &insn.registers_written);
    write!(
        out,
        r#","writeback":{},"post_index":{},"cc":{},"update_flags":{},"illegal":{}}}"#,
        insn.writeback,
        insn.post_index,
        insn.condition.unwrap_or(16),
        insn.updates_flags,
        insn.soft_fail
    )
    .unwrap();
}

fn query() -> Result<(), Box<dyn Error>> {
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    let mut out = String::new();
    for line in stdin.lock().lines() {
        let line = line?;
        let mut fields = line.split_whitespace();
        let addr = u64::from_str_radix(fields.next().ok_or("missing address")?, 16)?;
        let flags: u8 = fields.next().ok_or("missing flags")?.parse()?;
        let hex = fields.next().ok_or("missing bytes")?;
        if fields.next().is_some() || (hex != "-" && (!hex.is_ascii() || hex.len() % 2 != 0)) {
            return Err("expected hexadecimal address, decimal flags and hex bytes or '-'".into());
        }
        let mut bytes = Vec::new();
        if hex != "-" {
            for i in (0..hex.len()).step_by(2) {
                bytes.push(u8::from_str_radix(&hex[i..i + 2], 16)?);
            }
        }
        let arch = AArch64 {
            endian: if flags & 1 != 0 {
                Endian::Big
            } else {
                Endian::Little
            },
            apple_proprietary: flags & 2 != 0,
            relative_offsets: flags & 4 != 0,
            real_operands: flags & 8 != 0,
            register_aliases: flags & 16 != 0,
            explicit_wide_immediates: flags & 32 != 0,
            unsigned_immediates: flags & 64 != 0,
        };
        out.clear();
        match arch.decode_one(&bytes, addr) {
            Ok(insn) => record(&mut out, &insn),
            Err(DecodeError::Invalid { .. }) => out.push_str(r#"{"error":"invalid"}"#),
            Err(DecodeError::Truncated { .. }) => out.push_str(r#"{"error":"truncated"}"#),
            Err(DecodeError::Unsupported { opcode, .. }) => {
                out.push_str(r#"{"error":"unsupported","opcode":"#);
                quote(&mut out, opcode);
                out.push('}');
            }
        }
        writeln!(stdout, "{out}")?;
    }
    stdout.flush()?;
    Ok(())
}

fn render(buf: &mut String, insn: &impl std::fmt::Display) -> usize {
    buf.clear();
    write!(buf, "{insn}").unwrap();
    black_box(buf.as_bytes()).len()
}

fn bench<B: Backend>(
    path: &str,
    rounds: usize,
    arch: B,
    counts: impl Fn(&B::Record) -> (usize, usize),
) -> Result<(), Box<dyn Error>>
where
    B::Record: std::fmt::Display,
{
    let bytes = std::fs::read(path)?;
    if bytes.is_empty() || rounds == 0 {
        return Err("invalid corpus or repeat count".into());
    }
    let decoded: Vec<_> = arch
        .instructions(&bytes, 0x1000)
        .collect::<Result<_, _>>()?;
    let mut checksum = 0usize;
    let mut text = String::with_capacity(192);
    let start = Instant::now();
    for _ in 0..rounds {
        for insn in arch.instructions(black_box(&bytes), 0x1000) {
            let insn = insn?;
            checksum = checksum.wrapping_add(counts(black_box(&insn)).0);
        }
    }
    let decode = start.elapsed().as_secs_f64();
    let start = Instant::now();
    for _ in 0..rounds {
        for insn in black_box(&decoded) {
            checksum = checksum.wrapping_add(render(&mut text, insn));
        }
    }
    let format = start.elapsed().as_secs_f64();
    let start = Instant::now();
    for _ in 0..rounds {
        for insn in arch.instructions(black_box(&bytes), 0x1000) {
            let insn = insn?;
            checksum = checksum.wrapping_add(render(&mut text, &insn) + counts(&insn).1);
        }
    }
    let total = start.elapsed().as_secs_f64();
    println!(
        r#"{{"decode_seconds":{decode},"format_seconds":{format},"total_seconds":{total},"iterations":{},"checksum":{checksum}}}"#,
        decoded.len() * rounds
    );
    Ok(())
}

fn benchmark(mode: &str, path: &str, rounds: usize) -> Result<(), Box<dyn Error>> {
    // Each backend produces its own typed record. All phases consume the same fields.
    macro_rules! run {
        ($arch:expr) => {
            bench(path, rounds, $arch, |insn| {
                (
                    insn.id.0 as usize + insn.operands.len(),
                    insn.registers_read.len() + insn.registers_written.len(),
                )
            })
        };
    }
    match mode {
        "wasm" => bench(path, rounds, opstone::wasm::Wasm, |i| {
            (usize::from(i.id.0) + i.operands.len(), 0)
        }),
        "sparc" => bench(path, rounds, opstone::sparc::Sparc::default(), |i| {
            (usize::from(i.id.0) + i.operands.len(),i.implicit_reads().count()+i.implicit_writes().count())
        }),
        "powerpc" => bench(
            path,
            rounds,
            opstone::powerpc::PowerPc::new(opstone::powerpc::Mode::PPC64, Endian::Big),
            |i| (usize::from(i.id.0) + i.operands.len(),
                 i.implicit_reads().count() + i.implicit_writes().count()),
        ),
        "mips32" => bench(
            path,
            rounds,
            opstone::mips::Mips::new(opstone::mips::Mode::MIPS32, Endian::Little),
            |i| {
                (
                    usize::from(i.id.0) + i.operands.len(),
                    i.implicit_reads().count() + i.implicit_writes().count(),
                )
            },
        ),
        "tms320c64x" => run!(opstone::tms320c64x::Tms320C64x {endian: Endian::Big, detail: true}),
        "sh" => run!(opstone::sh::SuperH::new(opstone::sh::Cpu::Sh4A, Endian::Little).with_fpu(true)),
        "m680x" => run!(opstone::m680x::M680x::new(opstone::m680x::Cpu::Hd6309)),
        "systemz" => run!(opstone::systemz::SystemZ),
        "m68k" => run!(opstone::m68k::M68k(opstone::m68k::Cpu::M68040)),
        "tricore" => run!(opstone::tricore::TriCore(opstone::tricore::Profile::Tc162)),
        "xcore" => run!(opstone::xcore::XCore),
        "mos65xx" => run!(opstone::mos65xx::Mos65xx::default()),
        "bpfel" | "cbpf" => {
            let mode = if mode == "bpfel" {
                opstone::bpf::Mode::Extended
            } else {
                opstone::bpf::Mode::Classic
            };
            bench(path, rounds, opstone::bpf::Bpf::new(mode, Endian::Little), |i| {
                (
                    usize::from(i.id.0) + i.operands.len(),
                    usize::from(i.implicit_read().is_some()) + usize::from(i.implicit_write().is_some()),
                )
            })
        }
        "rv32c" | "rv64c" => {
            let mode = if mode == "rv32c" {
                opstone::riscv::Mode::Rv32
            } else {
                opstone::riscv::Mode::Rv64
            };
            bench(path, rounds, opstone::riscv::RiscV::new(mode, true), |i| {
                (
                    usize::from(i.id.0) + i.operands.len(),
                    i.implicit_reads().count() + i.implicit_writes().count(),
                )
            })
        }
        "evm" => bench(path, rounds, opstone::evm::Evm, |i| {
            (usize::from(i.id.0) + usize::from(i.push_immediate().is_some()), 0)
        }),
        "a64" => run!(AArch64::default()),
        "arm" => run!(Arm::new(arm::Mode::Arm, Endian::Little)),
        "thumb" => run!(Arm::new(arm::Mode::Thumb, Endian::Little)),
        "x32" => run!(X86::new(x86::Mode::X32)),
        "x64" => run!(X86::new(x86::Mode::X64)),
        _ => Err("unknown benchmark mode".into()),
    }
}

fn stream(path: &str, address: &str) -> Result<(), Box<dyn Error>> {
    let bytes = std::fs::read(path)?;
    let start = u64::from_str_radix(address, 16)?;
    let mut buf = String::new();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for item in AArch64::default().instructions(&bytes, start) {
        buf.clear();
        record(&mut buf, &item?);
        writeln!(stdout, "{buf}")?;
    }
    stdout.flush()?;
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => query(),
        [cmd, path, address] if cmd == "stream" => stream(path, address),
        [cmd, path, rounds] if cmd == "bench" => benchmark("a64", path, rounds.parse()?),
        [cmd, mode, path, rounds] if cmd == "bench" => benchmark(mode, path, rounds.parse()?),
        _ => Err("usage: probe [stream file address-hex | bench [mode] corpus.bin rounds]".into()),
    }
}
