//! Invoke the 5.0.9 EVM and WebAssembly printers' callback formats with C argument types.
use super::allocation::{call_format, Vsnprintf};
use super::bindings::{cs_insn, cs_wasm};
use super::translate::{names, Record};
use std::ffi::{c_char, c_ulong, CStr};

struct Stream {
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

    fn output(&mut self, mut write: impl FnMut(Vsnprintf, *mut c_char, usize) -> i32) {
        // SStream_concat passes one byte less than the remaining array length.
        let capacity = self.buf.len() - 1 - self.len;
        if capacity == 0 {
            return;
        }
        let n = write(self.callback, self.buf[self.len..].as_mut_ptr(), capacity);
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
        slot.mnemonic[..m].copy_from_slice(&data[..m]);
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
    arch: u32,
    r: &Record,
    bytes: &[u8],
    slot: &mut cs_insn,
) -> bool {
    if !matches!(arch, 11 | 13) {
        return false;
    }
    let Some(name) = names(arch).and_then(|t| t.lookup('i', r.id)) else {
        return false;
    };
    let mut out = Stream {
        buf: [0; 512],
        len: 0,
        callback: cb,
    };
    if arch == 11 {
        out.literal(name.to_bytes());
        if (0x60..=0x7f).contains(&r.id) {
            out.literal(b"\t");
            for &b in &bytes[1..r.size] {
                emit!(out, c"%02x", i32::from(b));
            }
        }
    } else {
        wasm(&mut out, name, unsafe { &r.detail.__bindgen_anon_1.wasm });
    }
    out.publish(slot);
    true
}
