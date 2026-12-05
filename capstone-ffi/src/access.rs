//! Derive register access from a public C record, including a caller-owned copy.
use crate::bindings::*;
pub(super) unsafe fn registers(arch: u32, d: &cs_detail) -> (Vec<u16>, Vec<u16>) {
    let mut reads: Vec<_> = d
        .regs_read
        .iter()
        .copied()
        .take(d.regs_read_count as usize)
        .collect();
    let mut writes: Vec<_> = d
        .regs_write
        .iter()
        .copied()
        .take(d.regs_write_count as usize)
        .collect();
    let mut add = |access: u8, reg: u32, repeat_read: bool| {
        if reg == 0 || reg > u32::from(u16::MAX) {
            return;
        }
        let r = reg as u16;
        if access & 1 != 0 && reads.len() < 64 && (repeat_read || !reads.contains(&r)) {
            reads.push(r);
        }
        if access & 2 != 0 && writes.len() < 64 && !writes.contains(&r) {
            writes.push(r);
        }
    };
    let mut account = |access, reg| add(access, reg, false);
    let u = &d.__bindgen_anon_1;
    match arch {
        0 => {
            for op in u.arm.operands.iter().take(usize::from(u.arm.op_count)) {
                match op.type_ {
                    ARM_OP_REG => account(op.access, op.__bindgen_anon_1.reg as u32),
                    ARM_OP_MEM => {
                        let m = op.__bindgen_anon_1.mem;
                        account(if u.arm.writeback { 3 } else { 1 }, m.base);
                        account(1, m.index);
                    }
                    _ => {}
                }
            }
        }
        1 => {
            for op in u.arm64.operands.iter().take(usize::from(u.arm64.op_count)) {
                match op.type_ {
                    ARM64_OP_REG => account(op.access, op.__bindgen_anon_1.reg),
                    ARM64_OP_MEM => {
                        let m = op.__bindgen_anon_1.mem;
                        account(if u.arm64.writeback { 3 } else { 1 }, m.base);
                        account(1, m.index);
                    }
                    _ => {}
                }
            }
        }
        3 => {
            for op in u.x86.operands.iter().take(usize::from(u.x86.op_count)) {
                match op.type_ {
                    X86_OP_REG => add(op.access, op.__bindgen_anon_1.reg, false),
                    X86_OP_MEM => {
                        let m = op.__bindgen_anon_1.mem;
                        // The 5.0.9 x86 helper appends an explicit segment for each memory
                        // operand, including a repeated ES on a string instruction.
                        add(1, m.segment, true);
                        add(1, m.base, false);
                        add(1, m.index, false);
                    }
                    _ => {}
                }
            }
        }
        17 => {
            for op in u.tricore.operands.iter().take(usize::from(u.tricore.op_count)) {
                match op.type_ {
                    1 => account(op.access, op.__bindgen_anon_1.reg),
                    3 => account(1, u32::from(op.__bindgen_anon_1.mem.base)),
                    _ => (),
                }
            }
        }
        14 => {
            for op in u.bpf.operands.iter().take(usize::from(u.bpf.op_count)) {
                match op.type_ {
                    1 => account(op.access, op.__bindgen_anon_1.reg.into()),
                    4 => account(1, op.__bindgen_anon_1.mem.base),
                    _ => (),
                }
            }
            reads.sort_unstable();
            writes.sort_unstable();
        }
        _ => {}
    }
    (reads, writes)
}
