//! Special register operands of Thumb M-profile MRS and MSR.
use super::*;
include!("simd/mclass_registers.rs");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemRegister {
    /// Public M-class register encoding, or the numeric selector when unnamed.
    pub encoding: u16,
    /// Uses the banked-register namespace for the encoded CPU mode.
    pub banked: bool,
    /// Selector carried in the reference operand, including DSP mask bits when applicable.
    pub sysm: u16,
    pub mask: u8,
    pub name: Option<&'static str>,
}

pub(super) fn system_register(c: Ctx, w: u32) -> Option<Result<Instruction, DecodeError>> {
    let thumb = c.mode == Mode::Thumb;
    if thumb && w >> 24 != 0xf3 || !thumb && (w >> 28 == 15 || (w >> 24) & 15 != 1) {
        return None;
    }
    let table: &[u8] = if thumb {
        include_bytes!("simd/Thumb232.bin")
    } else {
        include_bytes!("simd/ARM32.bin")
    };
    let (write, banked) = crate::tablegen::traverse(
        table,
        w,
        |p| simd::feature(c, p),
        |id, _, _| match id {
            T2MRS_M => Some((false, false)),
            T2MSR_M => Some((true, false)),
            T2MRSBANKED | MRSBANKED => Some((false, true)),
            T2MSRBANKED | MSRBANKED => Some((true, true)),
            _ => None,
        },
    )?;
    let sys = if banked {
        let encoding = if thumb {
            (w >> 15 & 32) | (w & 16) | (w >> if write { 8 } else { 16 } & 15)
        } else {
            (w >> 17 & 32) | (w >> 4 & 16) | (w >> 16 & 15)
        } as u16;
        let Ok(k) = BANKED.binary_search_by_key(&encoding, |s| s.0) else {
            return Some(Err(c.invalid()));
        };
        SystemRegister {
            encoding,
            sysm: encoding & 15,
            mask: 255,
            name: Some(BANKED[k].1),
            banked: true,
        }
    } else {
        mclass_selector(w, write)
    };
    let op = Operand {
        value: OperandValue::SystemRegister(sys),
        access: if write { WR } else { RD },
        shift: None,
    };
    let gp = if thumb {
        if write {
            w >> 16
        } else {
            w >> 8
        }
    } else if write {
        w
    } else {
        w >> 12
    };
    if write {
        let mut i = c.instruction(Id::MSR, "msr", vec![op, reg(gp & 15, RD)]);
        if !banked {
            i.flags(false);
        }
        Some(Ok(i))
    } else {
        Some(Ok(c.instruction(
            Id::MRS,
            "mrs",
            vec![reg(gp & 15, WR), op],
        )))
    }
}

fn mclass_selector(w: u32, write: bool) -> SystemRegister {
    let low = (w & 255) as u16;
    let bits = ((w >> 10) & 3) as u16;
    let extended = write && low < 4 && bits % 2 != 0;
    let key = if extended {
        if bits == 1 {
            low
        } else {
            0x300 | low
        }
    } else if write && low < 4 {
        0x200 | low
    } else {
        0x100 | low
    };
    let sysm = if extended { low | (bits << 10) } else { low };
    let found = SYSREGS
        .binary_search_by_key(&key, |s| s.0)
        .ok()
        .map(|k| SYSREGS[k]);
    SystemRegister {
        banked: false,
        encoding: found.map_or(low, |s| s.1),
        sysm,
        mask: (low & 15) as u8,
        name: found.map(|s| s.2),
    }
}
