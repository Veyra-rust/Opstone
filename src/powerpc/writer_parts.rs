//! Typed fragments for the 5.0.9 formatting callback.
use super::{classes, writer, Atom, Instruction, Syntax};
use std::ffi::CStr;

pub(super) fn register_name(id: u16, syntax: Syntax) -> &'static str {
    let s = classes::RAW_NAMES[id as usize];
    if syntax == Syntax::RegisterNames {
        return s;
    }
    if s.starts_with(['r', 'f', 'q', 'v']) {
        if s.as_bytes().get(1) == Some(&b's') {
            &s[2..]
        } else {
            &s[1..]
        }
    } else if let Some(r) = s.strip_prefix("cr") {
        if r.len() > 2 {
            &r[..r.len() - 2]
        } else {
            r
        }
    } else {
        s
    }
}

pub enum WriterPart {
    Literal(&'static str),
    Number(i64),
    CommaNumber(u32),
    Target(u64),
    ConditionRegister(u8, Option<&'static str>),
}
pub struct BranchAlias<'a> {
    pub format: &'static CStr,
    pub condition: &'a str,
    pub hint: &'a str,
    pub encoded_id: u16,
}
impl Instruction {
    #[doc(hidden)]
    pub fn writer_branch_alias(&self) -> Option<BranchAlias<'_>> {
        let (fmt, suffix) = match self.desc.0 {
            "gBC" => (c"b%s", ""),
            "gBCA" => (c"b%sa", "a"),
            "gBCCTR" => (c"b%sctr", "ctr"),
            "gBCCTRL" => (c"b%sctrl", "ctrl"),
            "gBCL" => (c"b%sl", "l"),
            "gBCLA" => (c"b%sla", "la"),
            "gBCLR" => (c"b%slr", "lr"),
            "gBCLRL" => (c"b%slrl", "lrl"),
            _ => return None,
        };
        let name = self.mnemonic();
        let (name, hint) = if name.ends_with(['+', '-']) {
            name.split_at(name.len() - 1)
        } else {
            (name, "")
        };
        Some(BranchAlias {
            format: fmt,
            condition: name.strip_prefix('b')?.strip_suffix(suffix)?,
            hint,
            encoded_id: self.desc.1,
        })
    }
    #[doc(hidden)]
    pub fn lookup_branch_alias(name: &str) -> Option<(u16, u16)> {
        writer::branch_alias(name)
    }
    #[doc(hidden)]
    pub fn capstone5_alias_template(&self) -> Option<&'static [u8]> {
        self.alias_template
    }
    #[doc(hidden)]
    pub fn visit_writer(&self, syntax: Syntax, mut f: impl FnMut(WriterPart)) {
        self.visit_writer_registers(syntax, |part, _| f(part))
    }
    /// Includes the original stable register name for the numeric-syntax C printer.
    #[doc(hidden)]
    pub fn visit_writer_registers(
        &self,
        syntax: Syntax,
        mut f: impl FnMut(WriterPart, Option<&'static str>),
    ) {
        let manual = matches!(
            self.mnemonic(),
            "sldi" | "slwi" | "srwi" | "dcbt" | "dcbtst"
        );
        let mut parts = self.atoms.iter().peekable();
        while let Some(a) = parts.next() {
            let reg = match *a {
                Atom::Reg(id) if syntax == Syntax::Numeric => Some(classes::RAW_NAMES[id as usize]),
                _ => None,
            };
            f(
                match *a {
                    Atom::Text(", ") if manual && matches!(parts.peek(), Some(Atom::Int(_))) => {
                        let Some(Atom::Int(n)) = parts.next() else {
                            unreachable!()
                        };
                        WriterPart::CommaNumber(*n as u32)
                    }
                    Atom::Text(t) => WriterPart::Literal(t),
                    Atom::Int(n) => WriterPart::Number(n),
                    Atom::Uint(n) => WriterPart::Number(n as i64),
                    Atom::Branch(n) => WriterPart::Target(n),
                    Atom::Reg(id) => WriterPart::Literal(register_name(id, syntax)),
                    Atom::Cr { number, bit } => WriterPart::ConditionRegister(number, bit),
                },
                reg,
            );
        }
    }
}
