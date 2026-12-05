//! Lower the selected opcode and printer-selected alias to public operands and text atoms.
use super::{
    classes, decode::sign, writer, Atom, Cow, Desc, Instruction, InstructionId, Layout, Operand,
    Piece, Raw, Register,
};

fn public(raw: u16) -> Register {
    Register(classes::PUBLIC_REG[usize::from(raw)])
}

impl Instruction {
    fn comma(&mut self) {
        self.atoms.push(Atom::Text(", "));
    }
    fn immediate(&mut self, value: i64) {
        self.atoms.push(Atom::Int(value));
        self.operands.push(Operand::Immediate(value));
    }
    fn unsigned(&mut self, value: u64) {
        self.atoms.push(Atom::Uint(value));
        self.operands.push(Operand::Immediate(value as i64));
    }
    fn operand(&mut self, v: Raw) {
        match v {
            Raw::Reg(r) => {
                self.atoms.push(Atom::Reg(r));
                self.operands.push(Operand::Register(public(r)));
            }
            Raw::Imm(n) => self.immediate(i64::from(n as i32)),
        }
    }
    fn branch(&mut self, offset: i64) {
        let base = if self.desc.5 { 0 } else { self.address };
        let target = base.wrapping_add_signed(i64::from((offset as i32).wrapping_mul(4)));
        self.atoms.push(Atom::Branch(target));
        self.operands.push(Operand::Immediate(target as i64));
    }
    fn piece(&mut self, p: Piece, args: &[Raw]) -> Option<()> {
        let at = |i: u8| args.get(usize::from(i)).copied();
        let imm = |i| at(i).and_then(Raw::imm);
        let reg = |i| at(i).and_then(Raw::reg);
        use Piece::*;
        match p {
            Text(t) => self.atoms.push(Atom::Text(t)),
            Operand(i) => self.operand(at(i)?),
            FixedImm(n) => self
                .operands
                .push(super::Operand::Immediate(i64::from(n as i32))),
            AbsBranchOperand(i) | BranchOperand(i) => self.branch(imm(i)?),
            S16ImmOperand(i) => self.immediate(i64::from(imm(i)? as i16)),
            S5ImmOperand(i) => self.immediate(sign(imm(i)? as u32, 5)),
            U16ImmOperand(i) => self.unsigned(u64::from(imm(i)? as u16)),
            U1ImmOperand(i) | U2ImmOperand(i) | U3ImmOperand(i) | U4ImmOperand(i)
            | U5ImmOperand(i) | U6ImmOperand(i) | U7ImmOperand(i) | U8ImmOperand(i)
            | U10ImmOperand(i) | U12ImmOperand(i) => self.unsigned(u64::from(imm(i)? as u32)),
            MemRegImm(i) | PSMemRegImm(i) | TLSCall(i) => {
                let r = reg(i + 1)?;
                let displacement = match p {
                    MemRegImm(_) => i32::from(imm(i)? as i16),
                    PSMemRegImm(_) => sign(imm(i)? as u32, 12) as i32,
                    _ => 0,
                };
                if !matches!(p, TLSCall(_)) {
                    self.atoms.push(Atom::Int(displacement.into()));
                }
                self.atoms.push(Atom::Text("("));
                let base = if matches!(p, MemRegImm(_)) && r == classes::REG_R0 {
                    self.atoms.push(Atom::Text("0"));
                    Register(0)
                } else {
                    self.atoms.push(Atom::Reg(r));
                    public(r)
                };
                self.atoms.push(Atom::Text(")"));
                self.operands
                    .push(super::Operand::Memory { base, displacement });
            }
            MemRegReg(i) => {
                if reg(i)? == classes::REG_R0 {
                    self.atoms.push(Atom::Text("0"));
                } else {
                    self.operand(at(i)?);
                }
                self.comma();
                self.operand(at(i + 1)?);
            }
            crbitm(i) => {
                let r = reg(i)?;
                let cr = if (classes::REG_CR0..=classes::REG_CR7).contains(&r) {
                    r - classes::REG_CR0
                } else {
                    0
                };
                self.atoms.push(Atom::Uint(0x80 >> cr));
            }
            Predreg(i) => {
                self.branch_condition = predicate(imm(i)? as u16).0;
                self.operand(at(i + 1)?);
            }
        }
        Some(())
    }
    fn layout(&mut self, layout: &'static Layout, args: &[Raw]) -> Option<()> {
        self.mnemonic = if layout.0.contains("@Pred") {
            let (cc, label, hint) = predicate(args.first()?.imm()? as u16);
            self.branch_condition = cc;
            Cow::Owned(
                layout
                    .0
                    .replace("@Predcc_0@", label)
                    .replace("@Predpm_0@", hint),
            )
        } else if layout.0.contains("@ATBits") {
            let hint = match args.get(1)?.imm()? {
                2 => "-",
                3 => "+",
                _ => "",
            };
            Cow::Owned(layout.0.replace("@ATBitsAsHint_1@", hint))
        } else {
            Cow::Borrowed(layout.0)
        };
        for &p in layout.1 {
            self.piece(p, args)?;
        }
        Some(())
    }
    fn short_alias(
        &mut self,
        name: &'static str,
        id: InstructionId,
        first: Raw,
        second: Raw,
        imm: Option<i64>,
    ) {
        self.id = id;
        self.mnemonic = Cow::Borrowed(name);
        self.operand(first);
        self.comma();
        self.operand(second);
        if let Some(n) = imm {
            self.comma();
            self.immediate(n);
        }
    }
}
fn predicate(code: u16) -> (u16, &'static str, &'static str) {
    let (n, s) = match code & 31 {
        6 | 14 if code < 128 => (code - 2, "-"),
        7 | 15 if code < 128 => (code - 3, "+"),
        _ => (code, ""),
    };
    let label = match n {
        36 => "le",
        76 => "eq",
        4 => "ge",
        44 => "gt",
        68 => "ne",
        108 => "un",
        100 => "nu",
        1024 | 1025 => "invalid-predicate",
        _ => "lt",
    };
    (n, label, if n >= 1024 { "invalid-predicate" } else { s })
}

fn manual(i: &mut Instruction, args: &[Raw]) -> bool {
    use InstructionId as Id;
    let (name, id, a, b, n) = match (i.desc.0, args) {
        ("RLWINM", [a, b, Raw::Imm(sh), Raw::Imm(mb), Raw::Imm(me)])
            if *mb == 0 && *me == 31 - sh =>
        {
            ("slwi", Id::SLWI, *a, *b, Some(*sh))
        }
        ("RLWINM", [a, b, Raw::Imm(sh), Raw::Imm(mb), Raw::Imm(31)]) if *mb == 32 - sh => {
            ("srwi", Id::SRWI, *a, *b, Some(*mb))
        }
        ("OR" | "OR8", [a, b, c]) if b == c => ("mr", Id::MR, *a, *b, None),
        ("RLDICR" | "RLDICR_32", [a, b, Raw::Imm(sh), Raw::Imm(me)]) if *me == 63 - sh => {
            ("sldi", Id::SLDI, *a, *b, Some(*sh))
        }
        ("DCBT" | "DCBTST", [Raw::Imm(h), a, b]) => {
            let (name, id) = match (i.desc.0, *h) {
                ("DCBT", 16) => ("dcbtt", Id::DCBTSTT),
                ("DCBT", _) => ("dcbt", Id::DCBT),
                (_, 16) => ("dcbtstt", Id::DCBTSTT),
                _ => ("dcbtst", Id::DCBTST),
            };
            (name, id, *a, *b, (!matches!(h, 0 | 16)).then_some(*h))
        }
        ("DCBF", [Raw::Imm(h @ (0 | 1 | 3)), a, b]) => {
            let (name, id) = match h {
                0 => ("dcbf", Id::DCBF),
                1 => ("dcbfl", Id::DCBFL),
                _ => ("dcbflp", Id::DCBFLP),
            };
            (name, id, *a, *b, None)
        }
        _ => return false,
    };
    i.short_alias(name, id, a, b, n);
    true
}

fn conditional(i: &mut Instruction, args: &[Raw]) -> bool {
    let suffix = match i.desc.0 {
        "gBC" => "",
        "gBCA" => "a",
        "gBCCTR" => "ctr",
        "gBCCTRL" => "ctrl",
        "gBCL" => "l",
        "gBCLA" => "la",
        "gBCLR" => "lr",
        "gBCLRL" => "lrl",
        _ => return false,
    };
    let [Raw::Imm(bo), Raw::Reg(bi @ 312..=343), Raw::Imm(off)] = *args else {
        return false;
    };
    let cr = ((bi - 312) & 7) as u8;
    let bit = usize::from((bi - 312) >> 3);
    let bits = ["eq", "gt", "lt", "so"];
    let cond = match bo {
        0..=1 => "dnzf",
        2..=3 => "dzf",
        4..=7 => ["ne", "le", "ge", "ns"][bit],
        8..=9 => "dnzt",
        10..=11 => "dzt",
        12..=15 => bits[bit],
        _ if bo & 2 == 0 => "dnz",
        _ => "dz",
    };
    let hint = match bo {
        6 | 14 | 24 | 26 => "-",
        7 | 15 | 25 | 27 => "+",
        _ => "",
    };
    let mut mn = format!("b{cond}{suffix}");
    if let Some((id, cc)) = writer::branch_alias(&mn) {
        if id != 0 {
            i.id = InstructionId(id);
        }
        i.branch_condition = cc;
    }
    if bo < 4 || (8..12).contains(&bo) {
        i.atoms.push(Atom::Cr {
            number: cr,
            bit: Some(bits[bit]),
        });
        i.operands.push(Operand::Register(Register(bi)));
        i.branch_condition = [76, 44, 12, 140][bit];
    } else if bo < 16 && cr > 0 {
        i.atoms.push(Atom::Cr {
            number: cr,
            bit: None,
        });
        i.operands
            .push(Operand::Register(Register(Register::CR0.0 + u16::from(cr))));
    }
    if off != 0 {
        if !i.atoms.is_empty() {
            i.comma();
        }
        i.branch(off);
    }
    mn.push_str(hint);
    i.mnemonic = Cow::Owned(mn);
    true
}

pub(super) fn instruction(op: u16, mut args: Vec<Raw>, address: u64) -> Option<Instruction> {
    let desc: &'static Desc = writer::OPS.get(usize::from(op))?;
    let field = match desc.0 {
        "B" | "BA" | "BL" | "BLA" => Some((0, 24)),
        "gBC" | "gBCA" | "gBCL" | "gBCLA" => Some((2, 14)),
        _ if (classes::OP_BDNZ..=classes::OP_BDZP).contains(&op) => Some((0, 14)),
        _ => None,
    };
    if let Some((idx, width)) = field {
        if let Some(Raw::Imm(v)) = args.get_mut(idx) {
            *v = sign(*v as u32, width);
        }
    }
    let mut i = Instruction {
        address,
        size: 4,
        id: InstructionId(desc.1),
        operands: Vec::new(),
        branch_condition: 0,
        branch_hint: 0,
        updates_cr0: desc.3.contains(&Register::CR0.0),
        desc,
        mnemonic: Cow::Borrowed(""),
        alias_template: None,
        atoms: Vec::new(),
    };
    if !manual(&mut i, &args) && !conditional(&mut i, &args) {
        if let Some(alias) = desc
            .7
            .iter()
            .find(|alias| alias.0.iter().all(|condition| condition.matches(&args)))
        {
            i.layout(&alias.1, &args)?;
            i.alias_template = Some(alias.4);
            i.id = InstructionId(alias.2);
            if alias.3 != 0 {
                i.branch_condition = alias.3;
            }
        } else {
            i.layout(&desc.6, &args)?;
        }
    }
    // The release's post-printer also sees the leading CR bit expression in this alias.
    let cr_expression = matches!(
        i.atoms.first(),
        Some(Atom::Cr {
            number: 1..,
            bit: Some(_)
        })
    );
    i.branch_hint = if cr_expression || i.mnemonic.contains('+') && !i.mnemonic.contains(".+") {
        1
    } else if i.mnemonic.contains('-') {
        2
    } else {
        0
    };
    i.updates_cr0 |= i.mnemonic.contains('.');
    Some(i)
}
