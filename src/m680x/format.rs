use super::*;
use std::fmt::Write;

impl Instruction {
    pub fn mnemonic(&self) -> &'static str {
        if self.decoded_id == Id::ILLGL {
            "fcb"
        } else {
            self.decoded_id.name().unwrap_or("invld")
        }
    }
    pub fn write_operands(&self, out: &mut impl fmt::Write, unsigned: bool) -> fmt::Result {
        if self.decoded_id == Id::ILLGL {
            if let Some(Operand {
                value: OperandValue::Immediate(byte),
                ..
            }) = self.operands.first()
            {
                return write!(out, "${byte:02x}");
            }
        }
        let indexed = self
            .operands
            .iter()
            .any(|p| matches!(p.value, OperandValue::Indexed(_)));
        let delimiter = if self.decoded_id != Id::TFM && self.operands.len() > 1 && indexed {
            "; "
        } else {
            ", "
        };
        for (n, p) in self
            .operands
            .iter()
            .skip(self.mnemonic_operands as usize)
            .enumerate()
        {
            if n != 0 {
                out.write_str(delimiter)?
            }
            match p.value {
                OperandValue::Register(r) => out.write_str(r.name().unwrap_or("<invalid>"))?,
                OperandValue::Immediate(i) if unsigned => write!(
                    out,
                    "#{}",
                    i as u32
                        & match p.size {
                            1 => 255,
                            2 => 65535,
                            _ => u32::MAX,
                        }
                )?,
                OperandValue::Immediate(i) => write!(out, "#{i}")?,
                OperandValue::Constant(i) => write!(out, "{i}")?,
                OperandValue::Direct(i) => write!(out, "${i:02x}")?,
                OperandValue::Relative { address, .. } => write!(out, "${address:04x}")?,
                OperandValue::Extended { address, indirect } => {
                    if indirect {
                        write!(out, "[${address:04x}]")?
                    } else if address < 256 {
                        write!(out, ">${address:04x}")?
                    } else {
                        write!(out, "${address:04x}")?
                    }
                }
                OperandValue::Indexed(i) => i.write(out, self.cpu)?,
            }
        }
        Ok(())
    }
}
impl Indexed {
    fn write(self, out: &mut impl fmt::Write, cpu: Cpu) -> fmt::Result {
        if self.indirect {
            out.write_char('[')?
        }
        let pc = self.base == R::PC && self.offset_bits != 0;
        if self.offset_register != R::INVALID {
            out.write_str(self.offset_register.name().unwrap_or("<invalid>"))?
        } else if pc {
            write!(out, "${:04x}", self.offset_address)?
        } else if self.offset_bits != 0 {
            write!(out, "{}", self.offset)?
        } else if self.increment != 0 && cpu == Cpu::Cpu12 {
            write!(out, "{}", self.increment.unsigned_abs())?
        }
        if !self.omit_comma {
            out.write_str(", ")?
        }
        let step = match (self.increment, cpu) {
            (0, _) => "",
            (n, Cpu::Cpu12) if n < 0 => "-",
            (_, Cpu::Cpu12) => "+",
            (-2, _) => "--",
            (-1, _) => "-",
            (1, _) => "+",
            (2, _) => "++",
            _ => "",
        };
        if !self.post_increment {
            out.write_str(step)?
        }
        out.write_str(self.base.name().unwrap_or("<invalid>"))?;
        if pc {
            out.write_char('r')?
        }
        if self.post_increment {
            out.write_str(step)?
        }
        if self.indirect {
            out.write_char(']')?
        }
        Ok(())
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mnemonic())?;
        if self.operands.len() > self.mnemonic_operands as usize {
            f.write_char(' ')?;
            self.write_operands(f, false)?
        }
        Ok(())
    }
}
