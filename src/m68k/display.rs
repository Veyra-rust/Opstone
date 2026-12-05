use super::*;
use std::fmt::Write;

fn name(r: Register) -> &'static str {
    r.name().unwrap_or("invalid")
}
/// Format the stable register-mask spelling used by MOVEM and FMOVEM.
pub fn write_register_mask(out: &mut impl Write, bits: u32) -> fmt::Result {
    if bits == 0 {
        return out.write_str("#$0");
    }
    let mut first = true;
    for (group, prefix) in ["d", "a", "fp"].iter().enumerate() {
        let mut n = 0;
        while n < 8 {
            if bits & (1 << (group * 8 + n)) == 0 {
                n += 1;
                continue;
            }
            let start = n;
            while n < 7 && bits & (1 << (group * 8 + n + 1)) != 0 {
                n += 1;
            }
            if !first {
                out.write_char('/')?;
            }
            first = false;
            write!(out, "{prefix}{start}")?;
            if n > start {
                write!(out, "-{prefix}{n}")?;
            }
            n += 1;
        }
    }
    Ok(())
}
fn scale(out: &mut impl Write, n: u8) -> fmt::Result {
    if n != 0 {
        write!(out, " * {n}")?;
    }
    Ok(())
}
fn float(out: &mut impl Write, value: f64) -> fmt::Result {
    out.write_char('#')?;
    if value.is_nan() {
        out.write_str(if value.is_sign_negative() {
            "-nan"
        } else {
            "nan"
        })
    } else {
        write!(out, "{value:.6}")
    }
}
impl Instruction {
    pub fn write_mnemonic(&self, out: &mut impl Write) -> fmt::Result {
        if self.id.0 == 0 {
            return out.write_str("dc.w");
        }
        out.write_str(self.id.name().unwrap_or("invalid"))?;
        out.write_str(match (self.size_kind, self.operand_width) {
            (1, 1) => ".b",
            (1, 2) => ".w",
            (1, 4) => ".l",
            (2, 4) => ".s",
            (2, 8) => ".d",
            (2, 12) => ".x",
            _ => "",
        })
    }
    fn address_operand(&self, out: &mut impl Write, op: &Operand) -> fmt::Result {
        let m = op.memory;
        let sign = if m.displacement < 0 { "-" } else { "" };
        let pc = (self.address as u32).wrapping_add(2);
        let disp = m.displacement.unsigned_abs();
        let payload = op.encoded_value as u32;
        let addr_no = payload.wrapping_sub(M68K_REG_A0 as u32) as i32;
        let base_no = i32::from(m.base.0) - M68K_REG_A0 as i32;
        let idx = name(m.index);
        let size = if m.index_long { 'l' } else { 'w' };
        let mode = i64::from(op.address_mode);
        match mode {
            M68K_AM_NONE => match op.value {
                Value::RegisterMask(bits) => write_register_mask(out, bits)?,
                Value::RegisterPair(a, b) => write!(out, "{}:{}", name(a), name(b))?,
                Value::Register(r) => out.write_str(name(r))?,
                _ => {}
            },
            M68K_AM_REG_DIRECT_DATA => {
                write!(out, "d{}", payload.wrapping_sub(M68K_REG_D0 as u32) as i32)?
            }
            M68K_AM_REG_DIRECT_ADDR => write!(out, "a{addr_no}")?,
            M68K_AM_REGI_ADDR => write!(out, "(a{addr_no})")?,
            M68K_AM_REGI_ADDR_POST_INC => write!(out, "(a{addr_no})+")?,
            M68K_AM_REGI_ADDR_PRE_DEC => write!(out, "-(a{addr_no})")?,
            M68K_AM_REGI_ADDR_DISP => write!(out, "{sign}${disp:x}(a{base_no})")?,
            M68K_AM_PCI_DISP => write!(
                out,
                "${:x}(pc)",
                pc.wrapping_add_signed(i32::from(m.displacement))
            )?,
            M68K_AM_ABSOLUTE_DATA_SHORT => write!(out, "${payload:x}.w")?,
            M68K_AM_ABSOLUTE_DATA_LONG => write!(out, "${payload:x}.l")?,
            M68K_AM_IMMEDIATE => match (self.size_kind, self.operand_width) {
                (2, 4) => float(out, f64::from(f32::from_bits(payload)))?,
                (2, 8) => float(out, f64::from_bits(op.encoded_value))?,
                (2, _) => out.write_str("#<unsupported>")?,
                _ => write!(out, "#${payload:x}")?,
            },
            M68K_AM_PCI_INDEX_8_BIT_DISP => write!(
                out,
                "${:x}(pc, {idx}.{size})",
                pc.wrapping_add_signed(i32::from(m.displacement))
            )?,
            M68K_AM_AREGI_INDEX_8_BIT_DISP => {
                write!(out, "{sign}${disp:x}({}, {idx}.{size})", name(m.base))?
            }
            M68K_AM_PCI_INDEX_BASE_DISP | M68K_AM_AREGI_INDEX_BASE_DISP => {
                if mode == M68K_AM_PCI_INDEX_BASE_DISP {
                    write!(out, "${:x}(pc,", pc.wrapping_add(m.inner_displacement))?;
                } else {
                    if m.inner_displacement != 0 {
                        write!(out, "${:x}", m.inner_displacement)?;
                    }
                    out.write_char('(')?;
                    if m.base.0 != 0 {
                        write!(out, "a{base_no}, ")?;
                    }
                }
                write!(out, "{idx}.{size}")?;
                scale(out, m.scale)?;
                out.write_char(')')?;
            }
            M68K_AM_MEMI_POST_INDEX
            | M68K_AM_MEMI_PRE_INDEX
            | M68K_AM_PC_MEMI_POST_INDEX
            | M68K_AM_PC_MEMI_PRE_INDEX => {
                let post = matches!(mode, M68K_AM_MEMI_POST_INDEX | M68K_AM_PC_MEMI_POST_INDEX);
                out.write_str("([")?;
                if matches!(mode, M68K_AM_PC_MEMI_POST_INDEX | M68K_AM_PC_MEMI_PRE_INDEX) {
                    write!(out, "${:x}", pc.wrapping_add(m.inner_displacement))?;
                } else if m.inner_displacement != 0 {
                    write!(out, "${:x}", m.inner_displacement)?;
                }
                if m.base.0 != 0 {
                    if m.inner_displacement != 0 {
                        out.write_str(", ")?;
                    }
                    out.write_str(name(m.base))?;
                }
                if post {
                    out.write_char(']')?
                }
                if m.index.0 != 0 {
                    write!(out, ", {idx}.{size}")?;
                }
                scale(out, m.scale)?;
                if !post {
                    out.write_char(']')?
                }
                if m.outer_displacement != 0 {
                    write!(out, ", ${:x}", m.outer_displacement)?;
                }
                out.write_char(')')?;
            }
            M68K_AM_BRANCH_DISPLACEMENT => {
                if let Value::Branch { displacement, .. } = op.value {
                    write!(out, "${:x}", pc.wrapping_add_signed(displacement))?
                }
            }
            _ => {}
        }
        if m.bitfield {
            write!(out, "{{{}:{}}}", m.offset, m.width)?;
        }
        Ok(())
    }
    pub fn write_operands(&self, out: &mut impl Write) -> fmt::Result {
        if self.id.0 == 0 {
            return match self.operands.first() {
                Some(op) => write!(out, "${:x}", op.encoded_value as u32),
                None => out.write_str("$<unknown>"),
            };
        }
        if i64::from(self.id.0) == M68K_INS_CAS2 && self.operands.len() == 3 {
            self.address_operand(out, &self.operands[0])?;
            out.write_char(',')?;
            self.address_operand(out, &self.operands[1])?;
            let bits = self.operands[2].register_mask;
            return write!(
                out,
                ",({}):({})",
                name(Register(1 + (bits >> 4) as u16)),
                name(Register(1 + (bits & 0xf) as u16))
            );
        }
        for (i, op) in self.operands.iter().enumerate() {
            if i != 0 {
                out.write_str(", ")?;
            }
            self.address_operand(out, op)?;
        }
        Ok(())
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_mnemonic(out)?;
        if self.id.0 == 0 || !self.operands.is_empty() {
            out.write_char(' ')?;
            self.write_operands(out)?;
        }
        Ok(())
    }
}
