//! Translate the native 5.0.9 EVM record into the public detail union.
use crate::{bindings::cs_evm, translate::Record};
use opstone::{evm::Evm, Backend, InstructionSize};

pub(super) fn decode(bytes: &[u8], pc: u64) -> Option<Record> {
    let i = Evm.decode_one(bytes, pc).ok()?;
    let mut args = String::new();
    i.write_operands(&mut args).ok()?;
    let mut record = Record::new(u32::from(i.id.0), i.size(), i.mnemonic(), args);
    record.detail.__bindgen_anon_1.evm = cs_evm {
        pop: i.stack_pop(),
        push: i.stack_push(),
        fee: i.fee(),
    };
    for group in i.groups() {
        record.group(group as u8);
    }
    Some(record)
}
