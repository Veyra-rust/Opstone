# MIPS

Opstone implements the seven MIPS decoder tables from Capstone 5.0.9, pinned at `022575848782a4801fd150fdbc927effcbca0864`. The native API supports MIPS32, MIPS64, MIPS II/III, Release 6 and microMIPS with either byte order. It preserves the stable release's selection and precedence rules when width and ISA flags are combined.

```rust
use opstone::{mips::{InstructionId, Mips, Mode}, Backend, Endian};

let mips = Mips::new(Mode::MIPS32, Endian::Little);
let i = mips.decode_one(&0x8fa4_fff0u32.to_le_bytes(), 0x1000).unwrap();
assert_eq!(i.id, InstructionId::LW);
assert_eq!(i.to_string(), "lw $a0, -0x10($sp)");
```

Decoded records expose the public ID, instruction size, address, selected alias, registers, immediates, base-displacement memory operands, groups and implicit register accesses. The register lists preserve upstream order and duplicates. The stable C API returns `CS_ERR_ARCH` for the aggregate `cs_regs_access` query. Regular MIPS branch and jump helpers resolve absolute targets from the supplied PC. Compact branches preserve the displacement conventions of their pinned operand helpers.

In microMIPS, the decoder first tries the first halfword in the selected byte order. A 32-bit instruction always places its high halfword first, including in little-endian mode. A truncated Rust record reports the minimum number of bytes needed for that decode step. The stable C iterator retains its four-byte skip-data policy in microMIPS mode.

The generator reads the pinned Git objects, relocates the legacy 16-bit decoder-table jumps into the shared interpreter's representation, validates the resulting control flow and extracts 273 operand programs. It derives formatter layouts, alias predicates and metadata separately. The native and C ABI libraries have no upstream C dependency at runtime. [Generator](../tools/stable/gen_mips.py) · [Native backend](../src/mips/mod.rs) · [Attribution](../NOTICE)

## Verification

Both release libraries matched on **540,748 of 540,748 public requests**, including **293,176 accepted**. Each input used both `cs_disasm` and `cs_disasm_iter`. The comparator checks instruction IDs, size, PC, bytes, raw mnemonic and operand text, name lookups, implicit reads and writes, groups, typed operands, operand queries, aggregate access status, remaining bytes and the next PC. An additional control check opens all 128 combinations of the six permitted ISA/width bits and byte order, rejects the unsupported 16-bit mode bit, and verifies how a mode change affects decoding.

| Input | Requests | Accepted |
| --- | ---: | ---: |
| Official MC fixtures | 2,300 | 2,300 |
| Every 16-bit microMIPS parcel in both byte orders | 262,144 | 82,432 |
| Bit patterns derived from decoder leaves | 119,860 | 110,864 |
| Major/minor opcode selectors | 131,072 | 82,732 |
| Operand and branch boundaries | 24,192 | 14,170 |
| Hardware register selector | 28 | 26 |
| Mixed streams, truncation and skip-data | 1,152 | 652 |

The 52 official files contain 1,150 instructions. Both engines matched 949 literal fixture strings. After normalizing hexadecimal versus decimal immediates, zero displacement, whitespace and ABI register names, both matched all 1,150. Their raw text matched each other on every fixture.

The corpus reached **609 of 625 public IDs**. Five IDs have MIPS16 public mappings without corresponding decode leaves in these tables. They are `BTEQZ`, `BTNEZ`, `CMPI`, `JALRC` and `LI`. Eleven depend on the MIPS64r6 feature predicate, which is clear in the released configurations that select their table. They are `DAHI`, `DALIGN`, `DATI`, `DAUI`, `DBITSWAP`, `DMOD`, `DMODU`, `DMUH`, `DMUHU`, `DMULU` and `LDPC`. The 32-bit word space is sampled using the pinned decode leaves and deterministic selector patterns. [Differential harness](../capstone-ffi/tools/check_mips.py)

```sh
cargo test --locked --offline --test mips
python3 tools/stable/gen_mips.py /path/to/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --locked --offline --release --manifest-path capstone-ffi/Cargo.toml \
  --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_mips.py
cargo build --locked --offline --release --example probe
python3 capstone-ffi/tools/benchmark_mips.py --rounds 1000 --samples 5
```

## Release measurements

The corpus contains all 846 standard MIPS32 fixture instructions in file order, converted to little-endian bytes. Its SHA-256 is `a4c67760afc29a3dde6bdc8f4a6929ee17164c21420dd257e48130115d339ba6`. On macOS 27.3 arm64, each sample processed 846,000 instructions. The table reports the median of five samples after one warm-up. Both C libraries ran the same full-detail iterator client with MIPS32 mode. The native formatting measurement uses previously decoded records.

| API | Decode, million insn/s | Format, million insn/s | Combined, million insn/s |
| --- | ---: | ---: | ---: |
| Native Rust | 1.82 | 6.18 | 1.54 |
| Opstone stable C iterator | — | — | 1.18 |
| Reference C iterator | — | — | 2.30 |
