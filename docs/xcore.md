# XCore

Opstone decodes XCore’s two- and four-byte instructions in Rust. The native record keeps the encoded register and immediate operands, the public operand list, implicit register effects and jump-group membership. Callers can format it after decoding. The Capstone 5.0.9 C adapter maps this record to the numeric IDs and memory union in the published header.

The pinned C decoder reads little-endian instruction parcels for both mode zero and `CS_MODE_BIG_ENDIAN`. Its operand list can omit a printed memory expression. For example, bytes `09 fd ec a7` disassemble to `ldaw r8, r2[-9]`. The public list contains only `r8`, while the native record also exposes the fields used to print the index expression. Aggregate `cs_regs_access` returns the stable architecture error. Implicit register sets remain available through `cs_detail`. [Native backend](../src/xcore/mod.rs) · [Stable C adapter](../capstone-ffi/src/xcore.rs)

## Differential results

All **590,520 requests** matched Capstone `022575848782a4801fd150fdbc927effcbca0864` on status, instruction boundaries, IDs, bytes, both text fields, names, structured operands, memory direction, implicit registers, groups, query results and cursor state. The C library accepted 305,020 requests. Every one of the 120 public instruction IDs appeared. Each input ran through the allocating API and the iterator in both legal modes.

| Input | Requests | Requests returning instructions |
| --- | ---: | ---: |
| Every two-byte parcel | 262,144 | 236,988 |
| Long-form opcode and register selectors | 262,144 | 22,928 |
| Compound operand and fallback cases | 17,920 | 1,144 |
| Deterministically seeded four-byte windows | 48,000 | 43,692 |
| Prefixes of the upstream client stream | 264 | 248 |
| Short, invalid and skip-data streams | 48 | 20 |

The four-byte tests sample the encoding space. The original Python example produced the same 62 output lines against both shared libraries. The generator reads the decode tables, assembly writer, operand recipes, register and instruction mappings from the pinned Git objects. It converts the decoder jumps to the common Rust table interpreter’s representation and emits checked-in bytes and Rust descriptors. [Differential corpus](../capstone-ffi/tools/check_xcore.py) · [Generator](../tools/stable/gen_xcore.py) · [Attribution](../NOTICE)

## Release measurements

The corpus combines the upstream ten-instruction client sequence with one reference-selected instruction for each public ID, ordered by ID. It contains 130 instructions in 332 bytes, SHA-256 `8196444c720b1172263e87818d65aded3e3f34c8d392893ee1e3fab60698a3e2`. On Apple M4, macOS 27.3 arm64, each sample processed 390,000 instructions. The table gives the median of five samples after one warm-up. Both C measurements use the identical full-detail iterator client and consume instruction fields and text. The native format phase renders already-decoded records.

| API | Decode, million insn/s | Format, million insn/s | Combined, million insn/s |
| --- | ---: | ---: | ---: |
| Native Rust | 9.12 | 38.14 | 7.22 |
| Opstone stable C iterator | — | — | 2.32 |
| Reference C iterator | — | — | 9.33 |

```sh
cargo test --locked --offline --test xcore
python3 tools/stable/gen_xcore.py /path/to/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --release --locked --offline --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/layout.py
python3 capstone-ffi/tools/check_xcore.py
python3 capstone-ffi/tools/binding_clients.py
cargo build --release --locked --offline --example probe
python3 capstone-ffi/tools/benchmark_xcore.py --rounds 3000 --samples 5
```
