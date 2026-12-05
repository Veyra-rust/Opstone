//! x86 lowering for the pinned 5.0.9 C ABI.
use super::*;
#[path = "x86_stable_data.rs"]
mod data;
pub(super) fn decode(
    bytes: &[u8],
    pc: u64,
    mode_mask: u32,
    syntax: usize,
    unsigned: bool,
) -> Option<Record> {
    let mode = crate::callback_print::x86::decode_mode(mode_mask);
    let i = crate::callback_print::x86::instruction(bytes, pc, mode_mask, syntax)?;
    let display = i.display_with(if syntax == 2 {
        x86::Syntax::Att
    } else {
        x86::Syntax::Intel
    });
    let m = display.mnemonic();
    let args = crate::callback_print::x86::operand_text(&i, mode_mask, syntax, unsigned);
    let mut operands = display.operands();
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
    if unsigned
        && syntax == 2
        && i.target.is_none()
        && !matches!(i.id, x86::InstructionId::MOV | x86::InstructionId::MOVABS)
    {
        // The AT&T printer masks negative immediates by the declared opcode
        // width. Intel updates only the emitted text.
        if let Some(width @ 1..=63) = i.immediate_width() {
            for op in &mut operands {
                if let x86::OperandValue::Immediate(n) = &mut op.value {
                    if *n < 0 {
                        *n &= (1i64 << width) - 1;
                    }
                }
            }
        }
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
        } else if code == 0x68 && i.immediate_width() == Some(16) {
            // The release PUSHi16 printer reports two bytes even with REX.W.
            2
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
    if matches!(op,0xa4..=0xa7|0xaa..=0xaf) && matches!(mode, 2 | 8) {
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
        let count = csreg(match crate::callback_print::x86::decode_mode(mode) {
            x86::Mode::X16 => "cx",
            x86::Mode::X32 => "ecx",
            x86::Mode::X64 => "rcx",
        });
        d.regs_read[usize::from(d.regs_read_count)] = count;
        d.regs_read_count += 1;
        d.regs_write[usize::from(d.regs_write_count)] = count;
        d.regs_write_count += 1;
    }
    if matches!(name, "loop" | "loope" | "loopne") {
        if let Some(count) = match mode {
            2 => Some("cx"),
            4 => Some("ecx"),
            8 => Some("rcx"),
            _ => None,
        } {
            d.regs_read[0] = csreg(count);
            d.regs_write[0] = csreg(count);
            d.regs_read_count = 1;
            d.regs_write_count = 1;
        } else {
            // The release copies an empty implicit list, then stores EFLAGS
            // at index one for conditional loops, exposing a zero first slot.
            d.regs_read[0] = 0;
        }
        if name != "loop" {
            d.regs_read[1] = csreg("eflags");
            d.regs_read_count = 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_mask_uses_64_bit_registers_and_32_bit_relative_targets() {
        let pc = u64::MAX - 7;
        let branch = decode(&[0x48, 0x75, 0xa2], pc, 0, 0, false).unwrap();
        assert_eq!(branch.args, "0xffffff9d");
        let detail = unsafe { &branch.detail.__bindgen_anon_1.x86 };
        assert_eq!(
            unsafe { detail.operands[0].__bindgen_anon_1.imm },
            0xffffff9d
        );

        let insd = decode(&[0x6d], pc, 0, 0, false).unwrap();
        assert_eq!(insd.args, "dword ptr es:[rdi], dx");
        let memory = unsafe {
            insd.detail.__bindgen_anon_1.x86.operands[0]
                .__bindgen_anon_1
                .mem
        };
        assert_eq!(
            (memory.segment, memory.base),
            (X86.reg(Some("es")), X86.reg(Some("rdi")))
        );
    }

    #[test]
    fn combined_mode_decode_prioritizes_16_then_32() {
        for (mode, expected) in [
            (6, "word ptr es:[di], dx"),
            (10, "word ptr es:[di], dx"),
            (12, "dword ptr es:[edi], dx"),
            (14, "word ptr es:[di], dx"),
        ] {
            let i = decode(&[0x6d], 0, mode, 0, false).unwrap();
            assert_eq!(i.args, expected);
        }
    }

    #[test]
    fn redundant_rex_w_preserves_push_encoding_metadata() {
        let r = decode(&[0x66, 0x48, 0x68, 0, 0, 0, 0], 0, 8, 0, false).unwrap();
        assert_eq!(r.size, 7);
        assert_eq!(
            unsafe { r.detail.__bindgen_anon_1.x86.encoding.imm_size },
            2
        );
    }
    #[test]
    fn overwritten_transactional_prefix_uses_the_last_repeat_on_memory_xchg() {
        let r = decode(&[0xf2, 0xf0, 0xf3, 0x66, 0x86, 0x00], 0, 8, 0, false).unwrap();
        assert_eq!(r.mnemonic, "xrelease xchg");
    }
    #[test]
    fn explicit_es_override_on_string_source_appears_twice_in_read_list() {
        let r = decode(&[0x26, 0xa4], 0, 2, 0, false).unwrap();
        let (reads, _) = unsafe { crate::access::registers(3, &r.detail) };
        assert_eq!(
            reads
                .iter()
                .filter(|&&r| r == X86.reg(Some("es")) as u16)
                .count(),
            2
        );
    }
}
