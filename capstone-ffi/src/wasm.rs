//! Stable WebAssembly records share the native backend's opcode and group IDs.
use crate::bindings::{cs_wasm, cs_wasm_brtable, cs_wasm_op, cs_wasm_op__bindgen_ty_1 as Value};
use crate::translate::Record;
use opstone::{
    wasm::{Instruction, OperandValue, Wasm},
    Backend, InstructionSize,
};

pub(super) fn decode(bytes: &[u8], address: u64) -> Option<Record> {
    match Wasm.decode_one(bytes, address) {
        Ok(instruction) => record(instruction),
        Err(_) => partial_memory(bytes, address),
    }
}

// 5.0.9 accepts a complete alignment and an unreadable offset. The offset
// reader supplies zero and SIZE_MAX. Its length wraps to the alignment width.
// Decode the bounded alignment with the native parser to preserve its checks.
fn partial_memory(bytes: &[u8], address: u64) -> Option<Record> {
    if !matches!(bytes.first(), Some(0x28..=0x3e)) {
        return None;
    }
    let width = bytes[1..].iter().take(5).position(|b| b & 0x80 == 0)? + 1;
    let mut complete = [0; 7];
    complete[..=width].copy_from_slice(&bytes[..=width]);
    let instruction = Wasm.decode_one(&complete[..width + 2], address).ok()?;
    let mut result = record(instruction)?;
    result.size = width;
    // The C operand exposes its length as uint32_t on every supported host.
    unsafe { result.detail.__bindgen_anon_1.wasm.operands[1].size = u32::MAX };
    Some(result)
}

fn record(i: Instruction) -> Option<Record> {
    let mut args = String::new();
    if let [opstone::wasm::Operand {
        value: OperandValue::VarUint64(n),
        ..
    }] = i.operands.as_slice()
    {
        // The reference uses %lx here. Public detail retains the full 64-bit value.
        args = format!("0x{:x}", *n as std::ffi::c_ulong);
    } else {
        i.write_operands(&mut args).ok()?;
    }
    let mut record = Record::new(u32::from(i.id.0), i.size(), i.mnemonic(), args);
    record.group(i.group as u8);
    let mut detail = cs_wasm {
        op_count: i.operands.len() as u8,
        operands: [cs_wasm_op {
            type_: 0,
            size: 0,
            __bindgen_anon_1: Value { uint64: 0 },
        }; 2],
    };
    for (slot, op) in detail.operands.iter_mut().zip(i.operands) {
        let (kind, value) = match op.value {
            OperandValue::Int7(n) => (2, Value { int7: n }),
            OperandValue::VarUint32(n) => (3, Value { varuint32: n }),
            OperandValue::VarUint64(n) => (4, Value { varuint64: n }),
            OperandValue::Uint32(n) => (5, Value { uint32: n }),
            OperandValue::Uint64(n) => (6, Value { uint64: n }),
            OperandValue::BranchTable {
                address,
                targets,
                default_target,
            } => (
                8,
                Value {
                    brtable: cs_wasm_brtable {
                        length: targets.len() as u32,
                        address,
                        default_target,
                    },
                },
            ),
        };
        *slot = cs_wasm_op {
            type_: kind,
            size: u32::from(op.size),
            __bindgen_anon_1: value,
        };
    }
    record.detail.__bindgen_anon_1.wasm = detail;
    Some(record)
}
