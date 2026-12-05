use super::*;
use std::fmt::Write;

fn reg(r: Register) -> &'static str {
    r.name().unwrap_or("invalid")
}
fn suffix(size: u8) -> &'static str {
    match size {
        8 => ".b",
        16 => ".w",
        32 => ".l",
        64 => ".d",
        _ => "",
    }
}

fn transfer(f: &mut impl Write, d: DspOperation, xy: usize) -> fmt::Result {
    f.write_str(suffix(d.width))?;
    f.write_char(' ')?;
    for (n, kind) in d.kinds.iter().enumerate() {
        if n > 0 {
            f.write_char(',')?;
        }
        let name = reg(d.registers[n]);
        match kind {
            DspOperandKind::PreDecrement => write!(f, "@-{name}")?,
            DspOperandKind::Indirect => write!(f, "@{name}")?,
            DspOperandKind::PostIncrement => write!(f, "@{name}+")?,
            DspOperandKind::Indexed => write!(f, "@{name}+r{}", 8 + xy)?,
            DspOperandKind::Register => f.write_str(name)?,
            _ => (),
        }
    }
    Ok(())
}
fn pair(f: &mut impl Write, first: DspOperation, second: DspOperation, xy: usize) -> fmt::Result {
    let d = if xy == 0 { first } else { second };
    let unit = if xy == 0 { 'x' } else { 'y' };
    if d.opcode.0 == 1 {
        if first.opcode.0 == 1 && second.opcode.0 == 1 {
            write!(f, "nop{unit}")?;
        }
    } else {
        write!(f, "mov{unit}")?;
        transfer(f, d, xy)?;
    }
    if xy == 0 {
        f.write_char(' ')?;
    }
    Ok(())
}
fn parallel(f: &mut impl Write, d: DspOperation) -> fmt::Result {
    match d.condition {
        DspCondition::True => f.write_str("dct ")?,
        DspCondition::False => f.write_str("dcf ")?,
        _ => (),
    }
    let r = d.registers.map(reg);
    match d.opcode.0 {
        7 | 8 => write!(
            f,
            "{} {},{},{} pmuls {},{},{}",
            if d.opcode.0 == 7 { "psub" } else { "padd" },
            r[0],
            r[1],
            r[2],
            r[3],
            r[4],
            r[5]
        ),
        6 => write!(f, "pclr {} pmuls {},{},{}", r[3], r[0], r[1], r[2]),
        _ => {
            write!(f, "{} ", d.opcode.name().unwrap_or("invalid"))?;
            for i in 0..3 {
                if d.registers[i] != Register::INVALID {
                    f.write_str(r[i])?;
                } else if i == 0 {
                    write!(f, "#{}", d.immediate)?;
                }
                if i < 2 && d.registers[i + 1] != Register::INVALID {
                    f.write_char(',')?;
                }
            }
            Ok(())
        }
    }
}
impl Instruction {
    /// Render the reference mnemonic and operand columns, including parallel DSP slots.
    pub fn text(&self) -> (String, String) {
        let mut assembly = String::new();
        self.write_assembly(&mut assembly)
            .expect("String writes are infallible");
        match assembly.split_once(' ') {
            Some((mn, args)) => (mn.to_string(), args.trim_start().to_string()),
            None => (assembly, String::new()),
        }
    }
    pub fn write_assembly(&self, f: &mut impl Write) -> fmt::Result {
        use Operand::*;
        if self.id == InstructionId::DSP {
            return match self.operands.as_slice() {
                [Dsp(single)] => {
                    f.write_str("movs")?;
                    transfer(f, *single, 0)
                }
                [Dsp(x), Dsp(y)] => {
                    pair(f, *x, *y, 0)?;
                    pair(f, *x, *y, 1)
                }
                [Dsp(x), Dsp(y), Dsp(op)] => {
                    parallel(f, *op)?;
                    for (i, t) in [x, y].iter().enumerate() {
                        if t.opcode.0 != 1 {
                            f.write_char(' ')?;
                            pair(f, *x, *y, i)?;
                        }
                    }
                    Ok(())
                }
                _ => Err(fmt::Error),
            };
        }
        write!(
            f,
            "{}{}",
            self.id.name().unwrap_or("invalid"),
            suffix(self.data_width)
        )?;
        for (i, op) in self.operands.iter().enumerate() {
            f.write_char(if i == 0 { ' ' } else { ',' })?;
            match op {
                Register(r) => f.write_str(reg(*r))?,
                Immediate(v) => write!(f, "#{}", *v as i32)?,
                Memory(m) => {
                    use AddressMode::*;
                    let r = reg(m.register);
                    let d = m.displacement as i32;
                    match m.mode {
                        Indirect => write!(f, "@{r}")?,
                        PostIncrement => write!(f, "@{r}+")?,
                        PreDecrement => write!(f, "@-{r}")?,
                        Displacement => write!(f, "@({d},{r})")?,
                        IndexedR0 => write!(f, "@(r0,{r})")?,
                        GbrDisplacement => write!(f, "@({d},gbr)")?,
                        GbrIndexedR0 => f.write_str("@(r0,gbr)")?,
                        PcRelative => write!(f, "0x{:x}", m.displacement)?,
                        TbrDisplacement => write!(f, "@@({d},tbr)")?,
                    }
                }
                Dsp(_) => return Err(fmt::Error),
            }
        }
        Ok(())
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_assembly(f)
    }
}
