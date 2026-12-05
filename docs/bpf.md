# Classic and extended BPF

The native backend implements the classic and extended instruction sets in Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. Both byte orders use the common `Backend` and slice iterator.

```rust
use opstone::{Backend, Endian, bpf::{Bpf, Mode, OperandValue}};

let decoder = Bpf::new(Mode::Extended, Endian::Little);
let bytes = [0x79, 0xa1, 0xf8, 0xff, 0, 0, 0, 0];
let insn = decoder.decode_one(&bytes, 0x1000)?;
assert_eq!(insn.to_string(), "ldxdw r1, [r10+0xfff8]");
assert!(matches!(insn.operands[1].value,
    OperandValue::Memory { displacement: 0xfff8, .. }));
# Ok::<(), opstone::DecodeError>(())
```

The structured record retains unsigned immediates up to 64 bits, offset operands, packet memory references, classic scratch memory, header-length calculations and packet length. It exposes implicit accesses and sorted combined register sets. Branch operands preserve the reference's raw offsets. `branch_targets()` converts offsets in instruction slots to byte addresses and sign-extends extended BPF branch displacements. Classic conditionals expose both encoded destinations.

Normal instructions occupy eight bytes. Extended `lddw` in immediate mode combines the low word at offset 4 with the high word at offset 12. Following the pin, it accepts arbitrary values in the other continuation bytes. The reference uses the low register nibble for the destination in both endian modes and rejects writes to R10. Its accepted instruction set includes legacy XADD forms. Later ISA additions outside the pinned release have no separate lowering.

The C ABI implements architecture 14, mode changes, mode-sensitive register/instruction names, groups, operand count/index, register-access queries, allocating and iterative decoding, and eight-byte SKIPDATA. It returns zero for non-register operand access. The reference BPF printer writes access only for register operands and copies an uninitialized automatic struct into the public record.

## Verification

The ordinary Apple Clang 21 release matched all assigned fields for **525,306** requests, with 131,828 accepted requests. The sole raw difference on 86,802 requests was non-register operand access. An independent reference rebuild with `-ftrivial-auto-var-init=zero` matched **525,306/525,306 complete records**. The harness reports raw and assigned-field counts separately.

| Inputs | Requests | Accepted | Exact, zero-initialized reference |
| --- | ---: | ---: | ---: |
| Four upstream MC files, 169 entries | 338 | 338 | 338 |
| Every classic opcode word and every extended opcode/register byte combination, both byte orders | 524,288 | 131,348 | 524,288 |
| Buffer lengths from zero to 16 for representative opcodes | 408 | 40 | 408 |
| Concatenated instructions, rejected tails, SKIPDATA and addresses near wraparound | 80 | 62 | 80 |
| Helper/register calls and byte-swap immediate boundaries | 192 | 40 | 192 |

Each encoding runs through both `cs_disasm` and `cs_disasm_iter`. The comparator checks instruction IDs, sizes, PCs, exact mnemonic and text, bytes, name lookups, groups, explicit and implicit accesses, typed operands, operand queries, remaining input and next address. The four MC files also run against their recorded text expectations.

```sh
cargo test --locked --offline --test bpf
python3 tools/stable/gen_bpf.py /Volumes/owc/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /Volumes/owc/capstone
cargo build --locked --offline --manifest-path capstone-ffi/Cargo.toml --release \
  --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_bpf.py

cmake -S target/stable-abi/upstream -B target/stable-abi/bpf-zero \
  -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=ON \
  -DCAPSTONE_ARCHITECTURE_DEFAULT=OFF -DCAPSTONE_BPF_SUPPORT=ON \
  -DCAPSTONE_BUILD_TESTS=OFF -DCAPSTONE_BUILD_CSTOOL=OFF \
  -DCMAKE_C_COMPILER=clang -DCMAKE_C_FLAGS=-ftrivial-auto-var-init=zero
cmake --build target/stable-abi/bpf-zero --parallel
python3 capstone-ffi/tools/check_bpf.py --reference target/stable-abi/bpf-zero \
  --output target/stable-abi/bpf-zero-results --strict-raw
```

The generated data for this architecture comes from `tools/stable/gen_bpf.py`. It reads public numbers and names from the pinned Git objects and produces the Rust IDs and the mode-dependent C name tables. The core and the C adapter require no reference checkout at runtime.
