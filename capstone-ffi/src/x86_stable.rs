//! x86 lowering for the pinned 5.0.9 C ABI.
use super::*;
#[path = "x86_stable_data.rs"]
mod data;
fn masm_hex(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("0x") {
        out.push_str(before);
        let digits = after.bytes().take_while(u8::is_ascii_hexdigit).count();
        if digits == 0 {
            out.push_str("0x");
        } else {
            if after.as_bytes()[0].is_ascii_alphabetic() {
                out.push('0');
            }
            out.push_str(&after[..digits]);
            out.push('h');
        }
        rest = &after[digits..];
    }
    out.push_str(rest);
    out
}
pub(super) fn decode(
    bytes: &[u8],
    pc: u64,
    mode: u32,
    syntax: usize,
    unsigned: bool,
) -> Option<Record> {
    let mode = if mode & 2 != 0 {
        x86::Mode::X16
    } else if mode & 4 != 0 {
        x86::Mode::X32
    } else {
        x86::Mode::X64
    };
    let mut i = x86::X86::new(mode).decode_capstone5(bytes, pc).ok()?;
    // The 5.x Intel printer treats COMISDrm as a 128-bit memory reference.
    if i.raw_opcode() == 713 && syntax != 2 {
        if let Some(op) = i.operands.get_mut(1) {
            op.width = 128;
        }
    }
    let display = i.display_with(if syntax == 2 {
        x86::Syntax::Att
    } else {
        x86::Syntax::Intel
    });
    let m = display.mnemonic();
    let mut args = String::new();
    display.write_operands(&mut args).ok()?;
    let mut operands = display.operands();
    if syntax == 2 && matches!(i.id, x86::InstructionId::MOV | x86::InstructionId::MOVABS) {
        for op in &operands {
            if let x86::OperandValue::Immediate(v) = op.value {
                if v < 0 {
                    args = args.replace(&format!("$0x{:x}", v as u64), &format!("${}", v as u64));
                }
            }
        }
    }
    let code = i.encoding.opcode[0];
    if syntax == 2
        && operands.len() == 1
        && matches!(
            i.id,
            x86::InstructionId::AAD | x86::InstructionId::AAM | x86::InstructionId::PUSH
        )
        && matches!(operands[0].value, x86::OperandValue::Immediate(_))
    {
        let small = i.encoding.prefix[2] == 0x66;
        operands[0].width = match mode {
            x86::Mode::X16 if small => 32,
            x86::Mode::X16 => 16,
            x86::Mode::X32 if small => 16,
            x86::Mode::X32 => 32,
            x86::Mode::X64 if small || i.encoding.rex & 8 != 0 => 32,
            x86::Mode::X64 => 64,
        };
    }
    if syntax == 2
        && matches!(code, 0xd2 | 0xd3)
        && i.encoding.modrm >> 6 != 3
        && operands
            .first()
            .is_some_and(|o| o.value == x86::OperandValue::Register(x86::Register::CL))
    {
        operands.remove(0);
        if (i.encoding.modrm >> 3) & 7 == 2 {
            operands.push(x86::Operand {
                value: x86::OperandValue::Immediate(1),
                width: 0,
                access: opstone::Access(1),
                zero_masking: false,
                broadcast: None,
            });
        }
    }
    if syntax == 2 && matches!(code, 0xd0 | 0xd1) {
        if let Some(op) = operands
            .first_mut()
            .filter(|o| o.value == x86::OperandValue::Immediate(1))
        {
            op.width = 8;
        }
    }
    if matches!(i.id, x86::InstructionId::LCALL | x86::InstructionId::LJMP) && operands.len() == 2 {
        operands[1].width = 32;
    }
    if unsigned {
        for op in &mut operands {
            let x86::OperandValue::Immediate(value) = &mut op.value else {
                continue;
            };
            if *value >= 0 {
                continue;
            }
            let abs = value.unsigned_abs();
            let spelling = if abs > 9 {
                format!("-0x{abs:x}")
            } else {
                format!("-{abs}")
            };
            let marker = if syntax == 2 {
                format!("${spelling}")
            } else {
                spelling
            };
            let Some(pos) = args.rfind(&marker) else {
                continue;
            };
            let bits = if syntax == 2 {
                op.width
            } else if i.operands.len() > 1 {
                i.operands[0].width
            } else {
                64
            };
            let v = if (1..64).contains(&bits) {
                (*value as u64) & ((1u64 << bits) - 1)
            } else {
                *value as u64
            };
            let positive = if syntax == 2 {
                format!("$0x{v:x}")
            } else {
                format!("0x{v:x}")
            };
            args.replace_range(pos..pos + marker.len(), &positive);
            if syntax == 2 {
                *value = v as i64;
            }
        }
    }
    if syntax == 4 {
        args = masm_hex(&args);
    }
    let mut r = Record::new(
        X86.id(i.id.name()?).or_else(|| X86.id(&m))?,
        i.size(),
        &m,
        args,
    );
    r.raw = Some(i.raw_opcode());
    let reg = |v: x86::Register| X86.reg(v.name_in(mode));
    let (reads, writes) = display.registers_access();
    r.reads = regset(&reads, reg);
    r.writes = regset(&writes, reg);
    let d = unsafe { &mut r.detail.__bindgen_anon_1.x86 };
    let encoding = &i.encoding;
    d.prefix = encoding.prefix;
    d.opcode = encoding.opcode;
    d.rex = encoding.rex;
    d.avx_cc = u32::from(encoding.avx_cc);
    d.xop_cc = u32::from(encoding.xop_cc);
    d.modrm = encoding.modrm;
    d.sib = encoding.sib;
    d.sib_base = encoding.sib_base.map_or(0, reg);
    d.sib_index = encoding.sib_index.map_or(0, reg);
    d.sib_scale = encoding.sib_scale as i8;
    d.disp = encoding.displacement;
    d.__bindgen_anon_1.eflags = data::MASKS[usize::from(data::FLAGS[usize::from(i.raw_opcode())])];
    d.encoding = cs_x86_encoding {
        modrm_offset: encoding.modrm_offset,
        disp_offset: encoding.disp_offset,
        disp_size: encoding.disp_size,
        imm_offset: encoding.imm_offset,
        // 5.0.9 leaves the temporary encoding size uninitialized for far
        // pointers. Use zero, matching its Clang zero-initialized build.
        imm_size: if matches!(code, 0x9a | 0xea) {
            0
        } else {
            encoding.imm_size
        },
    };
    d.addr_size = (i.address_size / 8) as u8;
    d.avx_sae = display.suppress_all_exceptions();
    d.avx_rm = i.rounding.map_or(0, |v| v as u32);
    let mut explicit_reads = Vec::new();
    let mut explicit_writes = Vec::new();
    let metadata = &encodings::METADATA[usize::from(encodings::X86[usize::from(i.raw_opcode())])];
    let access = &metadata.3[..metadata.3.len().saturating_sub(1)];
    for (idx, (op, dst)) in operands.iter().zip(&mut d.operands).enumerate() {
        d.op_count += 1;
        dst.size = (op.width / 8) as u8;
        dst.access =
            if syntax == 2 && idx >= 2 && matches!(op.value, x86::OperandValue::Immediate(_)) {
                0
            } else if syntax == 2 {
                access.iter().rev().nth(idx).copied().unwrap_or(0)
            } else {
                access.get(idx).copied().unwrap_or(0)
            };
        // Fixed CL is appended in Intel and prepended after printing in AT&T.
        if idx == 2 && matches!(encoding.opcode, [0x0f, 0xa5 | 0xad, 0, 0]) {
            dst.access = u8::from(syntax == 2);
        }
        // X86_postprinter inserts the implicit one after access assignment.
        if op.width == 0
            && op.value == x86::OperandValue::Immediate(1)
            && i.id == x86::InstructionId::RCL
        {
            dst.access = 1;
        }
        dst.avx_zero_opmask = op.zero_masking;
        dst.avx_bcast = op.broadcast.map_or(0, |v| v.ilog2());
        match op.value {
            x86::OperandValue::Register(v) => {
                let id = reg(v);
                dst.type_ = X86_OP_REG;
                dst.__bindgen_anon_1.reg = id;
                if op.access.reads() {
                    explicit_reads.push(id as u16);
                }
                if op.access.writes() {
                    explicit_writes.push(id as u16);
                }
            }
            x86::OperandValue::Immediate(v) => {
                dst.type_ = X86_OP_IMM;
                dst.__bindgen_anon_1.imm = v;
            }
            x86::OperandValue::Memory(v) => {
                dst.type_ = X86_OP_MEM;
                let base = v.base.map_or(0, reg);
                let index = v.index.map_or(0, reg);
                let segment = v.segment.map_or(0, reg);
                explicit_reads.extend([base as u16, index as u16, segment as u16]);

                dst.__bindgen_anon_1.mem = x86_op_mem {
                    base,
                    index,
                    segment,
                    disp: v.displacement,
                    scale: i32::from(v.scale),
                };
            }
        }
    }
    let ir: Vec<_> = r
        .reads
        .iter()
        .copied()
        .filter(|n| !explicit_reads.contains(n))
        .collect();
    let iw: Vec<_> = r
        .writes
        .iter()
        .copied()
        .filter(|n| !explicit_writes.contains(n))
        .collect();
    r.implicit(&ir, &iw);
    r.flow(i.flow);
    if i.target.is_some() {
        r.group(7);
    }
    Some(r)
}
pub(super) fn finish(r: &mut Record, mode: u32, _syntax: usize) {
    let d = &mut r.detail;
    let csreg = |n: &str| X86.reg(Some(n)) as u16;
    let name = r.mnemonic.rsplit(' ').next().unwrap_or("");
    if X86.id("ret") == Some(r.id) {
        let sp = csreg(match mode {
            2 => "sp",
            4 => "esp",
            _ => "rsp",
        });
        d.regs_read[0] = sp;
        d.regs_write[0] = sp;
        d.regs_read_count = 1;
        d.regs_write_count = 1;
    }
    let op = unsafe { &d.__bindgen_anon_1.x86 }.opcode[0];
    if matches!(op,0xa4..=0xa7|0xaa..=0xaf) && mode != 4 {
        let canonical = X86.lookup('i', r.id).and_then(|n| n.to_str().ok());
        for rs in [
            &mut d.regs_read[..usize::from(d.regs_read_count)],
            &mut d.regs_write[..usize::from(d.regs_write_count)],
        ] {
            for id in rs {
                if *id == csreg("esi") {
                    *id = csreg(if mode == 2 { "si" } else { "rsi" });
                }
                if *id == csreg("edi") && canonical != Some("scasd") {
                    *id = csreg(if mode == 2 { "di" } else { "rdi" });
                }
            }
        }
    }
    if mode != 8 && matches!(name, "rdtsc" | "rdtscp") {
        let rs = if name == "rdtscp" {
            &["eax", "ecx", "edx"][..]
        } else {
            &["eax", "edx"][..]
        };
        for (dst, n) in d.regs_write.iter_mut().zip(rs) {
            *dst = csreg(n);
        }
        d.regs_write_count = rs.len() as u8;
    }
    if r.mnemonic.starts_with("rep") && matches!(op,0x6c..=0x6f|0xa4..=0xa7|0xaa..=0xaf) {
        let count = csreg(match mode {
            2 => "cx",
            4 => "ecx",
            _ => "rcx",
        });
        d.regs_read[usize::from(d.regs_read_count)] = count;
        d.regs_read_count += 1;
        d.regs_write[usize::from(d.regs_write_count)] = count;
        d.regs_write_count += 1;
    }
    if matches!(name, "loop" | "loope" | "loopne") {
        let count = csreg(match mode {
            2 => "cx",
            4 => "ecx",
            _ => "rcx",
        });
        d.regs_read[0] = count;
        d.regs_write[0] = count;
        d.regs_write_count = 1;
        d.regs_read_count = if name == "loop" {
            1
        } else {
            d.regs_read[1] = csreg("eflags");
            2
        };
    }
}
