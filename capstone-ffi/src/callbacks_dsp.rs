//! Dispatch SystemZ, C64x and PowerPC stable writer fragments to a caller-provided formatter.
use super::*;
use opstone::{
    systemz::{SystemZ, WriterPart},
    tms320c64x::{Displacement, Modification, Operand, Register, Tms320C64x},
    Backend, Endian,
};
use std::ffi::CString;
const LP64: bool = cfg!(all(
    target_pointer_width = "64",
    not(target_family = "windows"),
    not(target_vendor = "apple")
));
fn num32(s: &mut Stream, n: i64) {
    let fmt = match (n < 0, n.unsigned_abs() > 9) {
        (false, true) => c"0x%x",
        (false, false) => c"%u",
        (true, true) => c"-0x%x",
        (true, false) => c"-%u",
    };
    emit!(s, fmt, n.unsigned_abs() as u32);
}
pub(super) fn systemz(s: &mut Stream, bytes: &[u8], pc: u64) {
    let Ok(i) = SystemZ.decode_one(bytes, pc) else {
        return;
    };
    i.visit_writer(|part| match part {
        WriterPart::Literal(t) => s.literal(t.as_bytes()),
        WriterPart::Register(fmt, reg) => {
            let r = CString::new(reg).unwrap();
            emit!(s, fmt, r.as_ptr());
        }
        WriterPart::Number32(n) => num32(s, n),
        WriterPart::Number64(n) => {
            // The stable printInt64 helper special-cases C LONG_MIN.
            if n == i64::from(i32::MIN) && std::mem::size_of::<std::ffi::c_long>() == 4 {
                emit!(s, c"-0x%llx", n as u64);
            } else {
                numeric::int64(s, n);
            }
        }
        WriterPart::Length(n) => {
            let fmt = match (n > 9, LP64) {
                (true, true) => c"(0x%lx",
                (true, false) => c"(0x%llx",
                (false, true) => c"(%lu",
                (false, false) => c"(%llu",
            };
            emit!(s, fmt, n);
        }
    });
}
fn reg(r: Register) -> CString {
    CString::new(r.name().unwrap_or("")).unwrap()
}
fn c64x_operand(s: &mut Stream, op: Operand, mvc: bool) {
    match op {
        Operand::Register(r) => {
            let name = if mvc && r == Register::EFR {
                "EFR"
            } else if mvc && r == Register::IFR {
                "IFR"
            } else {
                r.name().unwrap_or("")
            };
            s.literal(name.as_bytes());
        }
        Operand::RegisterPair(r) => {
            let hi = reg(Register(r.0 + 1));
            let lo = reg(r);
            emit!(s, c"%s:%s", hi.as_ptr(), lo.as_ptr());
        }
        Operand::Immediate(n) => numeric::int64(s, n),
        Operand::Memory(m) => {
            let base = reg(m.base);
            if let Displacement::Constant(n) = m.displacement {
                if m.long_offset {
                    emit!(s, c"*+%s[0x%x]", base.as_ptr(), u32::from(n));
                    return;
                }
            }
            let (st, end) = if m.scaled { (91, 93) } else { (40, 41) };
            use Modification::*;
            match m.displacement {
                Displacement::Constant(n) => {
                    let fmt = match (m.modification, m.forward) {
                        (None, false) => c"*-%s%c%u%c",
                        (None, true) => c"*+%s%c%u%c",
                        (Pre, false) => c"*--%s%c%u%c",
                        (Pre, true) => c"*++%s%c%u%c",
                        (Post, false) => c"*%s--%c%u%c",
                        (Post, true) => c"*%s++%c%u%c",
                    };
                    emit!(s, fmt, base.as_ptr(), st, u32::from(n), end);
                }
                Displacement::Register(r) => {
                    let fmt = match (m.modification, m.forward) {
                        (None, false) => c"*-%s%c%s%c",
                        (None, true) => c"*+%s%c%s%c",
                        (Pre, false) => c"*--%s%c%s%c",
                        (Pre, true) => c"*++%s%c%s%c",
                        (Post, false) => c"*%s--%c%s%c",
                        (Post, true) => c"*%s++%c%s%c",
                    };
                    let offset = reg(r);
                    emit!(s, fmt, base.as_ptr(), st, offset.as_ptr(), end);
                }
            }
        }
    }
}
pub(super) fn c64x(s: &mut Stream, cfg: &crate::Config, bytes: &[u8], pc: u64) {
    let endian = if cfg.mode >> 31 != 0 {
        Endian::Big
    } else {
        Endian::Little
    };
    let Ok(i) = (Tms320C64x {
        endian,
        detail: cfg.detail,
    })
    .decode_one(bytes, pc) else {
        return;
    };
    let (name, fixed, mvc) = i.writer_layout();
    s.literal(name.as_bytes());
    if !i.operands.is_empty() || !fixed.is_empty() {
        s.literal(b"\t");
    }
    if name == "nop" && !i.operands.is_empty() {
        // The generated NOP_n spelling contains two literal tabs.
        s.literal(b"\t");
    }
    s.literal(fixed.as_bytes());
    for (idx, &op) in i.operands.iter().enumerate() {
        if idx > 0 {
            s.literal(b", ")
        }
        c64x_operand(s, op, mvc && idx == 0);
    }
    if !cfg.detail {
        return;
    }
    // The stable post-printer reads the *customized* first-pass output, splits
    // it at a tab and builds the final text in a fresh SStream.
    let data = s.buf[..s.len]
        .iter()
        .map(|&x| x as u8)
        .take_while(|&c| c != 0)
        .collect::<Vec<_>>();
    let tab = data.iter().position(|&x| x == b'\t');
    let (mnemonic, tail) = tab.map_or((&data[..], None), |at| (&data[..at], Some(&data[at + 1..])));
    s.len = 0;
    s.buf[0] = 0;
    if let Some(r) = i.condition {
        let name = reg(r);
        let c = if i.condition_zero { 33 } else { 124 };
        emit!(s, c"[%c%s]|", c, name.as_ptr());
    }
    s.literal(mnemonic);
    let mut suffix = c"";
    if let Some(text) = tail {
        if let Some(end) = text
            .iter()
            .position(|&b| b == b'[')
            .or_else(|| text.iter().position(|&b| b == b'('))
        {
            let index = text[..=end].iter().rposition(|b| matches!(b, b'a' | b'b'));
            if index.is_none_or(|i| i == 0) {
                s.len = 0;
                s.literal(b"Invalid!");
                return;
            }
            suffix = if text[index.unwrap()] == b'a' {
                c"1T"
            } else {
                c"2T"
            };
        }
    }
    if let Some(fmt) = i
        .unit
        .unit
        .checked_sub(1)
        .and_then(|n| [c".D%s%u", c".L%s%u", c".M%s%u", c".S%s%u"].get(n as usize))
    {
        emit!(s, fmt, suffix.as_ptr(), u32::from(i.unit.side));
    }
    if i.unit.crosspath > 0 {
        s.literal(b"X");
    }
    if let Some(tail) = tail {
        let t = CString::new(tail).unwrap();
        emit!(s, c"\t%s", t.as_ptr());
    }
    if i.parallel {
        s.literal(b"\t||");
    }
}

fn target(s: &mut Stream, n: u64) {
    let fmt = if n > 9 {
        hex64()
    } else if LP64 {
        c"%lu"
    } else {
        c"%llu"
    };
    emit!(s, fmt, n);
}

pub(super) fn powerpc(
    s: &mut Stream,
    cfg: &crate::Config,
    r: &mut Record,
    bytes: &[u8],
    slot: &mut cs_insn,
) {
    use opstone::powerpc::{Mode, PowerPc, Syntax, WriterPart as P};
    let Some(mode) = Mode::from_bits(cfg.mode & 0x7fff_ffff) else {
        return;
    };
    let endian = if cfg.mode >> 31 != 0 {
        Endian::Big
    } else {
        Endian::Little
    };
    let Ok(i) = PowerPc::new(mode, endian).decode_one(bytes, slot.address) else {
        return;
    };
    let syntax = if cfg.syntax == 3 {
        Syntax::Numeric
    } else {
        Syntax::RegisterNames
    };
    let d = unsafe { &mut r.detail.__bindgen_anon_1.ppc };
    if let Some(alias) = i.writer_branch_alias() {
        // The printer first constructs an alias template, then splits it and
        // prints its branch target into a second, fresh output buffer.
        let cond = CString::new(alias.condition).unwrap();
        emit!(s, alias.format, cond.as_ptr());
        s.literal(alias.hint.as_bytes());
        let mut dest = None;
        let mut encoded_cc = 0;
        i.visit_writer(syntax, |p| match p {
            P::ConditionRegister(cr, Some(bit)) => {
                s.literal(b" ");
                if cr > 0 {
                    emit!(s, c"4*cr%d+", i32::from(cr));
                }
                s.literal(bit.as_bytes());
                encoded_cc = match bit {
                    "eq" => 76,
                    "gt" => 44,
                    "lt" => 12,
                    "so" => 140,
                    _ => 0,
                };
            }
            P::ConditionRegister(cr, None) => emit!(s, c" cr%d", i32::from(cr)),
            P::Literal(", ") => s.literal(b","),
            P::Target(n) => {
                s.literal(b" ");
                dest = Some(n);
            }
            _ => {}
        });
        let tmp: Vec<u8> = s.buf[..s.len]
            .iter()
            .map(|&v| v as u8)
            .take_while(|&b| b != 0)
            .collect();
        let split = tmp
            .iter()
            .position(|b| matches!(b, b' ' | b'\t'))
            .unwrap_or(tmp.len());
        s.len = 0;
        s.buf[0] = 0;
        s.literal(&tmp[..split]);
        let full = std::str::from_utf8(&tmp[..split]).unwrap_or("");
        let m = full.strip_suffix(['-', '+', '.']).unwrap_or(full);
        let recognized = opstone::powerpc::Instruction::lookup_branch_alias(m);
        r.id = recognized
            .map(|v| v.0)
            .filter(|&id| id != 0)
            .unwrap_or(alias.encoded_id)
            .into();
        slot.id = r.id;
        d.bc = recognized
            .map(|v| v.1)
            .filter(|&cc| cc != 0)
            .unwrap_or(encoded_cc)
            .into();
        let mut template = tmp.clone();
        if dest.is_some() {
            // printAliasBcc appends this encoded custom-target operand before copying its template.
            template.extend_from_slice(b"$\xff\x03\x01");
        }
        let _alias = s.heap.printer_string(&template, template.len() + 1, split);
        let tail = tmp.get(split + 1..).unwrap_or_default();
        if !tail.is_empty() || dest.is_some() {
            s.literal(b"\t");
            s.literal(tail);
            if let Some(n) = dest {
                target(s, n);
            }
        }
    } else {
        let _alias = i.capstone5_alias_template().and_then(|raw| {
            let end = raw
                .iter()
                .position(|v| matches!(v, b' ' | b'\t' | b'$'))
                .unwrap_or(raw.len());
            s.heap.printer_string(raw, raw.len() + 1, end)
        });
        s.literal(i.mnemonic().as_bytes());
        let mut first = true;
        i.visit_writer_registers(syntax, |p, reg| {
            if first {
                s.literal(b"\t");
                first = false;
            }
            let _name = reg.and_then(|name| {
                let src = if let Some(r) = name.strip_prefix("cr") {
                    r
                } else if name.starts_with(['r', 'f', 'q', 'v']) {
                    if name.as_bytes().get(1) == Some(&b's') {
                        &name[2..]
                    } else {
                        &name[1..]
                    }
                } else {
                    name
                };
                let end = if name.starts_with("cr") && src.len() > 2 {
                    src.len() - 2
                } else {
                    src.len()
                };
                s.heap.printer_string(src.as_bytes(), src.len() + 1, end)
            });
            match p {
                P::Literal(t) => s.literal(t.as_bytes()),
                P::Number(n) => num32(s, n),
                P::CommaNumber(n) => {
                    let fmt = if n > 9 { c", 0x%x" } else { c", %u" };
                    emit!(s, fmt, n);
                }
                P::Target(n) => target(s, n),
                P::ConditionRegister(..) => {}
            }
        });
    }
    if cfg.detail
        && !matches!(
            i.mnemonic(),
            "mr" | "sldi"
                | "slwi"
                | "srwi"
                | "dcbt"
                | "dcbtt"
                | "dcbtst"
                | "dcbtstt"
                | "dcbfl"
                | "dcbflp"
                | "dcbf"
        )
    {
        // Stable PPC truncates its post-printer scratch at a literal space,
        // including a short first operand if the mnemonic is tab-separated.
        let data = &s.buf[..s.len];
        let split = data
            .iter()
            .position(|&c| c as u8 == b' ')
            .filter(|n| *n < slot.mnemonic.len())
            .unwrap_or(slot.mnemonic.len() - 1)
            .min(data.len());
        let prefix = &data[..split];
        d.bh = if prefix.contains(&(b'+' as c_char))
            && !data
                .windows(2)
                .any(|v| v[0] as u8 == b'.' && v[1] as u8 == b'+')
        {
            1
        } else if prefix.contains(&(b'-' as c_char)) {
            2
        } else {
            0
        };
        d.update_cr0 = i
            .implicit_writes()
            .any(|r| r == opstone::powerpc::Register::CR0)
            || prefix.contains(&(b'.' as c_char));
    }
}
