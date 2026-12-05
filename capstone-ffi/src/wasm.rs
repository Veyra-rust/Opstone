//! Stable WebAssembly records share the native backend's opcode and group IDs.
use crate::bindings::{cs_wasm, cs_wasm_brtable, cs_wasm_op, cs_wasm_op__bindgen_ty_1 as Value};
use crate::translate::Record;
use opstone::{
    wasm::{OperandValue, Wasm},
    Backend, InstructionSize,
};

pub(super) fn decode(bytes: &[u8], address: u64) -> Option<Record> {
    let i = Wasm.decode_one(bytes, address).ok()?;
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
