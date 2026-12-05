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

The generic `cs_detail.writeback` and architecture-specific `cs_arm64.writeback` fields are compared separately. On `stp d11, d16, [x15, #0x178]!` (word `0x6d97c1eb`), 5.0.9 leaves the generic flag clear and sets the ARM64 flag. The post-indexed word `0x6c9dceff` also sets `cs_arm64.post_index`. The expanded comparison and both 262,144-word independent samples matched all 993,728 requests with this distinction checked.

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

## Public instruction IDs

The 5.0.9 header declares 1,288 nonzero instruction IDs before `ARM64_INS_ENDING`. The two compiled C clients agreed on all 1,290 `cs_insn_name` queries, including INVALID and ENDING. The release can actually return 1,265 distinct IDs. Each has a matching full-record witness. The inventory checks the release mapping, generated alias programs and handwritten printer assignments for each declaration.

| Disposition | Count | Release behavior |
| --- | ---: | --- |
| Returned ID | 1,265 | Exact public records for at least one encoding per ID |
| No public ID producer | 16 | ASRV, CMLO, CMLS, CMPP, FACLE, FACLT, LSLV, LSRV, MOVA, MOVN, MOVZ, RORV, SXTL, SXTL2, UXTL and UXTL2 appear in the header but have no public mapping or alias assignment. For example, the register-shift encodings map to ASR, LSL, LSR and ROR. |
| Always replaced by a generated alias | 4 | All 16 CPY forms and eight INS forms select MOV. All three FCPY forms and three FDUP forms select FMOV. Their alias programs accept the register classes the decoder supplies and impose no immediate-value or register-equality condition. |
| Always replaced by a handwritten alias | 2 | The SBFM/UBFM branch in `AArch64InstPrinter.c` returns an extension, shift, insertion or extraction alias for every accepted immediate pair. |
| Rejected by the release decoder | 1 | The three STGP forms reach `DecodePairLdStInstruction`. Its transfer-class switch in `AArch64Disassembler.c` has no STGP case and returns failure. |

BFC is a separate spelling with no public enum entry. The release prints `bfc` with the BFM ID. Named HINT aliases include PSB and BTI. Their printed options add no structured operand in 5.0.9. Immediates 19, 22, 39 and 40 retain the HINT name.

The inventory ran 42,650 discovery requests, including 21,490 selector witnesses, 4,400 fixtures, all 128 HINT keys, all 16,384 immediate combinations for the four SBFM/UBFM widths and operations, and 45 STGP controls. It then replayed one accepted word per assignable ID through both byte orders, both immediate-sign options, the bulk and iterator APIs, and two PCs. All 20,240 replay records matched. This establishes a positive witness for every assignable ID. Operand combinations beyond the listed controls and arbitrary instruction streams remain outside these measurements.

```sh
python3 capstone-ffi/tools/check_arm64_ids.py
```

The checker writes an ID-sorted `witnesses.json` with the encoded word and complete public fields, a source disposition in `id-coverage.json`, and field-level mismatch reports in `target/stable-abi/arm64-ids`.

## Custom formatting callback

When a C client installs `cs_opt_mem.vsnprintf`, the ARM64 adapter uses the release's canonical and alias printer programs to distinguish literal text from formatted fragments. It replays the promoted arguments and accounts for replacement text when computing the next capacity. Typed vector lists and generic system register names also format into private buffers with capacities 32 and 128. The generator evaluates the pinned writer once per opcode, interns its helper and literal sequences, and packs the programs into a 97,802-byte table.

The callback client runs each input in four configurations, including detail off, unsigned operands, the iterator, modified letters and digits, and replacement with a one-character string. It compares each format string, capacity, promoted argument and formatted piece as a trace digest. It compares the returned ID, size, mnemonic and operand text directly.

| Inputs | C disassembly queries | Calls to the application formatter | Exact queries |
| --- | ---: | ---: | ---: |
| Official fixtures and expanded corpus | 1,895,360 | 2,605,400 | 1,895,360 |
| 262,144 additional words, seed 0x41524d3634484f4c | 1,048,576 | 551,936 | 1,048,576 |
| 262,144 independent words, seed 0x41524d3634484f32 | 1,048,576 | 551,964 | 1,048,576 |
| **Total** | **3,992,512** | **3,709,300** | **3,992,512** |

The first additional seed exposed a signed logical-immediate spelling difference for `ands x3, x19, #-3`. Its regression check now passes. Both additional seeds matched all public fields on all 524,288 queries, including 186,475 accepted instructions. Combined with the expanded record run, this gives 993,728 exact record comparisons and 515,659 accepted instructions, ahead of the separate official-fixture passes.

```sh
python3 tools/stable/gen_arm64_callbacks.py --check "$CAPSTONE"
python3 capstone-ffi/tools/check_arm64_callbacks.py
for seed in 0x41524d3634484f4c 0x41524d3634484f32; do
    python3 capstone-ffi/tools/check_arm64.py --seed "$seed" --count 262144
    python3 capstone-ffi/tools/check_arm64_callbacks.py --seed "$seed" --count 262144
done
```
