# Stable ARM64 public records

The C adapter uses the ARM64 decision tables at Capstone 5.0.9, commit `022575848782a4801fd150fdbc927effcbca0864`. It selects the release encoding before resolving its operands. The native Rust AArch64 API continues to follow the separately pinned development revision.

The generator extracts the release instruction IDs, primary and fallback decision tables, register-access and group metadata, and AT, DC, IC and TLBI system aliases. It evaluates the canonical generated printer on each opcode during generation to extract its immediate-formatting rules. Only Rust and the generated data are needed at runtime.

## Public C comparison

The reference and Rust archives were independently linked to the same C client. It compares acceptance, consumed bytes, PC and record size, text, public ID, groups, implicit and aggregate register access, condition and flag metadata, writeback/post-index, and typed operands. For each operand it compares the active value, vector lane and arrangement, shift, extender and access. The corpus alternates `cs_disasm` and `cs_disasm_iter`, both byte orders, signed and unsigned options, and PCs of 0x1000 and UINT64_MAX−7.

| Corpus | Queries | Accepted | Prior exact | Current exact |
| --- | ---: | ---: | ---: | ---: |
| Release decoder selectors, little endian | 21,490 | 20,768 | 11,934 | 21,490 |
| Same selectors, big endian and unsigned | 21,490 | 20,768 | 11,952 | 21,490 |
| Uniform words, seed 0x504152495459 | 65,536 | 23,448 | 60,893 | 65,536 |
| Focused alias variations | 476 | 360 | 364 | 476 |
| All 13-bit masks across eight scalar and scalable logical forms | 65,536 | 53,376 | 32,644 | 65,536 |
| All SYS operation keys, two register selections | 32,768 | 32,768 | 32,559 | 32,768 |
| All 16-bit read/write system-space keys, varying Rt | 131,072 | 131,068 | 130,963 | 131,072 |
| Second uniform sample, seed 0x48324e4557 | 131,072 | 46,628 | 122,100 | 131,072 |
| **Total** | **469,440** | **329,184** | **403,409** | **469,440** |

The earlier adapter returned 3,832 false accepts and 40 false rejects. The changes cover SVE and SME operand layouts, MOPS register/memory records, logical masks, generic system operations and aliases, immediate sign and formatting rules, and reserved encodings. No field differences remained in this corpus. The 4,400 official stable MC fixtures also matched all compared fields in both tested configurations. The selector sample varies unconstrained bits with four patterns. Uniform words and systematic subspaces test additional combinations, without exhausting all 2³² words.

## Reproduction

Run in the repository root with a C compiler, Python 3 and Rust.

```sh
export CAPSTONE=/Volumes/owc/capstone
capstone-ffi/tools/prepare-reference.sh "$CAPSTONE"
python3 tools/stable/gen_arm64_selector.py --check "$CAPSTONE"
cargo test --manifest-path capstone-ffi/Cargo.toml aarch64_stable
cargo build --manifest-path capstone-ffi/Cargo.toml --release --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_arm64.py
python3 capstone-ffi/tools/differential.py --arch AArch64 --strict --address 0x1000
python3 capstone-ffi/tools/differential.py --arch AArch64 --strict --opposite-endian --unsigned --address 0xfffffffffffffff8
```

The expanded check writes field-level counts and mismatch rows under `target/stable-abi/arm64-expanded`. Its `--quick` option runs 29,728 queries for a shorter local check.
