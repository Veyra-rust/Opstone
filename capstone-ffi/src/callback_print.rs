//! Forward stable printer fragments to the application's variadic formatting hook.
use super::allocation::{call_format, Vsnprintf};
use super::bindings::{cs_insn, cs_wasm};
use super::translate::{names, Record};
use std::ffi::{c_char, c_ulong, CStr};

struct Stream {
    heap: crate::allocation::Heap,
    buf: [c_char; 512],
    len: usize,
    callback: Vsnprintf,
}

impl Stream {
    fn literal(&mut self, text: &[u8]) {
        let left = self.buf.len() - self.len - 1;
        let n = left.min(text.len());
        for (out, &byte) in self.buf[self.len..][..n].iter_mut().zip(text) {
            *out = byte as c_char;
        }
        self.len += n;
        self.buf[self.len] = 0;
    }

    fn current_formatter(&self) -> Vsnprintf {
        self.heap.formatter().unwrap_or(self.callback)
    }
    fn output(&mut self, mut write: impl FnMut(Vsnprintf, *mut c_char, usize) -> i32) {
        // SStream_concat passes one byte less than the remaining array length.
        let capacity = self.buf.len() - 1 - self.len;
        if capacity == 0 {
            return;
        }
        let n = write(
            self.current_formatter(),
            self.buf[self.len..].as_mut_ptr(),
            capacity,
        );
        if let Ok(n) = usize::try_from(n) {
            self.len += (capacity - 1).min(n);
        }
        self.buf[self.len] = 0;
    }

    fn publish(&self, slot: &mut cs_insn) {
        let data = &self.buf[..self.len];
        let data = &data[..data.iter().position(|c| *c == 0).unwrap_or(data.len())];
        let space = |b: c_char| matches!(b as u8, b' ' | b'\t');
        let split = data.iter().position(|&b| space(b)).unwrap_or(data.len());
        let mut tail = &data[split..];
        while tail.first().is_some_and(|&c| space(c)) {
            tail = &tail[1..];
        }
        let m = split.min(slot.mnemonic.len() - 1);
        for (dst, &src) in slot.mnemonic[..m].iter_mut().zip(data) { *dst=if src as u8==b'|' {b' ' as c_char} else {src}; }
        slot.mnemonic[m] = 0;
        let n = tail.len().min(slot.op_str.len() - 1);
        slot.op_str[..n].copy_from_slice(&tail[..n]);
        slot.op_str[n] = 0;
    }
}

macro_rules! emit {
    ($out:expr, $format:expr $(,$value:expr)*) => {
        $out.output(|cb,p,n| unsafe {call_format(cb,p,n,$format.as_ptr() $(,$value)*)})
    };
}

#[path="callbacks_dsp.rs"]
mod dsp;
mod aarch64;
mod arm;
mod mcus;
mod mips_sparc;
pub(crate) mod x86;
mod numeric;
mod bpf;
mod m680x;
mod mos;
mod sh;

/// C99 PRIx64 on the target C ABI.
fn hex64() -> &'static CStr {
    if cfg!(all(
        target_pointer_width = "64",
        not(target_family = "windows"),
        not(target_vendor = "apple")
    )) {
        c"0x%lx"
    } else {
        c"0x%llx"
    }
}
fn wasm(out: &mut Stream, name: &CStr, detail: &cs_wasm) {
    // Public WASM mnemonics are literal format strings and contain no percent conversions.
    emit!(out, name);
    let ops = &detail.operands[..usize::from(detail.op_count)];
    match ops {
        [] => {}
        [a, b] => {
            emit!(
                out,
                c"\t0x%x, 0x%x",
                a.__bindgen_anon_1.varuint32,
                b.__bindgen_anon_1.varuint32
            );
        }
        [op] => {
            let v = &op.__bindgen_anon_1;
            match op.type_ {
                2 => emit!(out, c"\t%d", i32::from(v.int7)),
                3 => emit!(out, c"\t0x%x", v.varuint32),
                4 => emit!(out, c"\t0x%lx", v.varuint64 as c_ulong),
                5 => emit!(out, c"\t0x%2x", v.uint32),
                6 => {
                    let fmt = if cfg!(all(
                        target_pointer_width = "64",
                        not(target_family = "windows"),
                        not(target_vendor = "apple")
                    )) {
                        c"\t0x%2lx"
                    } else {
                        c"\t0x%2llx"
                    };
                    emit!(out, fmt, v.uint64);
                }
                8 => {
                    let table = unsafe { v.brtable };
                    emit!(out, c"\t0x%x, [", table.length);
                    emit!(out, c"0x%x", table.address as u32);
                    emit!(out, c"], 0x%x", table.default_target);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

pub(super) fn render(
    cb: Vsnprintf,
    engine: &crate::Engine,
    cfg: &crate::Config,
    r: &mut Record,
    bytes: &[u8],
    slot: &mut cs_insn,
) -> bool {
    let arch = cfg.arch;
    if !matches!(arch, 0..=17) {
        return false;
    }
    let mut out = Stream {
        buf: [0; 512],
        len: 0,
        callback: cb,
        heap: engine.heap,
    };
    match arch {
        1 => {
            let Some(&data) = bytes.first_chunk::<4>() else { return false };
            let word = if cfg.mode >> 31 != 0 {
                u32::from_be_bytes(data)
            } else {
                u32::from_le_bytes(data)
            };
            aarch64::render(&mut out, r, word);
        }
        0 => arm::render(&mut out, cfg, r, bytes, engine.tables.as_ref()),
        8 => mcus::m68k(&mut out, r, slot.address),
        17 => mcus::tricore(&mut out, cfg, bytes, slot.address),
        4 => dsp::powerpc(&mut out,cfg,r,bytes,slot),
        6 => dsp::systemz(&mut out, bytes, slot.address),
        9 => dsp::c64x(&mut out,cfg,bytes,slot.address),
        3 => x86::render(&mut out, cfg, r, bytes, slot.address),
        2 | 5 => mips_sparc::render(&mut out,cfg,bytes,slot.address),
        7 | 15 => numeric::render(&mut out,cfg,r,bytes,slot.address),
        10 => m680x::render(&mut out, cfg, r),
        12 => mos::render(&mut out, cfg, r, bytes),
        16 => sh::render(&mut out, r),
        14 => bpf::render(&mut out, cfg, r),
        11 => {
            let Some(name) = names(11).and_then(|t| t.lookup('i', r.id)) else {
                return false;
            };
            out.literal(name.to_bytes());
            if (0x60..=0x7f).contains(&r.id) {
                out.literal(b"\t");
                for &b in &bytes[1..r.size] {
                    emit!(out, c"%02x", i32::from(b));
                }
            }
        }
        _ => {
            let Some(name) = names(13).and_then(|t| t.lookup('i', r.id)) else {
                return false;
            };
            wasm(&mut out, name, unsafe { &r.detail.__bindgen_anon_1.wasm });
        }
    }
    out.publish(slot);
    true
}
