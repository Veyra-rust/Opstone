# RISC-V

The native backend decodes the RV32 and RV64 integer, multiplication, atomic and floating-point encodings in Capstone 5.0.9. It also supports compressed instructions in either mode. It reads little-endian instruction parcels. The stable reference is commit `022575848782a4801fd150fdbc927effcbca0864`.

```rust
use opstone::{riscv::{InstructionId, Mode, RiscV}, Backend};

let rv = RiscV::new(Mode::Rv64, true);
let bytes = 0x0005_8513u32.to_le_bytes();
let instruction = rv.decode_one(&bytes, 0x1000).unwrap();
assert_eq!(instruction.id, InstructionId::ADDI);
assert_eq!(instruction.to_string(), "mv a0, a1");
assert_eq!(instruction.operands.len(), 2);
assert_eq!(instruction.encoded_operands().len(), 3);
```

The instruction ID describes the encoded operation. The mnemonic and public operands follow the reference's chosen alias. The encoded operand list retains values that the stable detail API omits, including CSR numbers, floating-point rounding modes and fence masks. Ordinary loads and stores expose a structured memory operand. The stable compressed load/store records expose a base register and displacement separately. Branch immediates contain signed byte displacements. The Rust `branch_target()` method adds the displacement to the supplied virtual address with wrapping arithmetic.

The C adapter accepts all combinations of `CS_MODE_RISCV32`, `CS_MODE_RISCV64` and `CS_MODE_RISCVC`. RV64 wins if both width bits are set, and clearing both selects RV32. Big-endian mode returns `CS_ERR_MODE` at open. The reference accepts legal mode changes through `cs_option` and continues decoding in the mode selected at open. Implicit register reads, writes and groups come from the released mapping table. The stable RISC-V aggregate `cs_regs_access` query returns `CS_ERR_ARCH`.

## Verification

The release C and Rust libraries produced identical records for all **713,396 requests**, with **269,370 accepted**. Accepted cases exercised all **272 public instruction IDs**. Each case runs through both the allocating and iterator C entry points. The two official MC fixture files supply 16 instructions with independent expected text. Additional comparisons cover instruction boundaries, continuation addresses, bytes, IDs, names, text, structured operands, effective-address flags, implicit registers, groups, operand queries and register access error state.

| Input | Requests | Accepted |
| --- | ---: | ---: |
| Official fixtures | 32 | 32 |
| Every 16-bit parcel in RV32/RV64 with and without C | 524,288 | 185,956 |
| 32-bit opcode, function and extension selectors | 122,880 | 49,866 |
| Fence masks and dedicated fence encodings | 1,032 | 1,032 |
| Alias predicate combinations | 64,512 | 32,240 |
| System instructions | 44 | 28 |
| Length and mode boundaries | 448 | 64 |
| Mixed streams and skip-data | 160 | 152 |

The 32-bit sample covers instruction selectors and selected operand boundaries. The supported instruction set is the pinned release's table, including its treatment of reserved encodings. Newer vector and bit-manipulation extensions lie outside that table.

```sh
cargo test --locked --offline --test riscv
python3 tools/stable/gen_riscv.py /Volumes/owc/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /Volumes/owc/capstone
cargo build --locked --offline --manifest-path capstone-ffi/Cargo.toml --release \
  --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_riscv.py
```

The generator reads the three decoder tables, operand extractors, alias rules, assembler writer, public IDs and names, and metadata from the pinned Git objects. It runs a symbolic writer during generation and verifies bytecode control flow. Checked-in tables and operand programs use the shared safe Rust interpreter at runtime. [Generator](../tools/stable/gen_riscv.py) · [Native backend](../src/riscv/mod.rs) · [Public comparison](../capstone-ffi/tools/check_riscv.py)
