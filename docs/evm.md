# EVM bytecode

Opstone supports all 135 allocated opcode bytes in Capstone 5.0.9's EVM backend. The reference is commit `022575848782a4801fd150fdbc927effcbca0864`. A caller can inspect the numeric opcode ID, the original PUSH immediate, stack pop/push counts, groups and the pinned table's static gas fee. The table describes the fork modeled by that release. For example, the byte used by PUSH0 in newer forks (`0x5f`) is reserved in this profile.

```rust
use opstone::{evm::Evm, Backend};
let insn = Evm.decode_one(&[0x62, 0x00, 0x12, 0xab], 0x400)?;
assert_eq!(insn.push_immediate(), Some(&[0x00, 0x12, 0xab][..]));
assert_eq!(insn.to_string(), "push3 0012ab");
# Ok::<(), opstone::DecodeError>(())
```

Native instruction size includes every immediate byte, up to 33 bytes for PUSH32. The 5.0.9 C ABI has a 24-byte instruction byte array. For a longer decoded instruction it returns the final 24 bytes, reports size 24, renders the full immediate and advances the iteration cursor by the full encoded length. This difference matters to clients using the C record's size to advance through a stream. [Stable C instruction filling](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/cs.c#L574)

## Differential verification

The sweep checked every opcode, lengths zero through 34, three payload patterns including leading zeroes and addresses near 64-bit wrap. It submitted each case through `cs_disasm` and `cs_disasm_iter` in each library. All **53,760 requests** matched. The results include 24,372 accepted records and 29,388 rejections. The comparator checks numeric IDs, sizes, text fields, returned bytes, ordered group IDs and names, stack effects, fees, instruction names and the iterator's updated pointer, remaining length and virtual address. The unmodified 5.0.9 Python EVM client produced identical output against both shared libraries.

```sh
cargo test --offline --locked --test evm
python3 tools/stable/gen_evm.py /path/to/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --release --offline --locked --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_evm.py
```

The generator reads the public header, opcode allocation, names, stack and gas descriptors, and group switch from the pinned Git objects. Native decode uses checked-in tables and requires no Capstone installation. [Generator](../tools/stable/gen_evm.py) · [Native regressions](../tests/evm.rs) · [Attribution](../NOTICE)
