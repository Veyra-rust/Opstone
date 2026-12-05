# ARM, Thumb and x86 differential verification

The behavioral reference is the local Capstone checkout at `3fac3cfada378a610c23c39cc027df449c27f5be`. The checkout reports Capstone 6.0.0-alpha12. The harness builds its ARM and x86 shared library in release mode and loads that library through the matching checkout's Python bindings. The Rust probe invokes the crate's public single-instruction and iterator APIs.

```sh
tools/modes/build-reference.sh /Volumes/owc/capstone
cargo build --offline --release --example modes_probe
python3 tools/modes/differential.py --reference /Volumes/owc/capstone
```

The last command writes the aggregate counts, per-field mismatch counts, register/operand differences, missing mnemonics and feature groups under `target/mode-differential/`. Each row in `mismatches.jsonl` includes the original fixture location, input, oracle record and Rust output. Use `--strict` to make differences fail the command. Replaying `cases.jsonl` with `--reuse-reference` speeds up local regression work after a Rust-only change.

## Inputs and comparison rules

- Every byte sequence in `suite/MC/ARM` and `suite/MC/X86` runs through both engines in its original execution mode. The harness also reads ARM and x86 inputs from the YAML files under `tests`, including mixed-architecture issue files. It uses Capstone's boundaries to evaluate each instruction independently, so a missing implementation cannot hide later instructions.
- Comparisons use x86 Intel syntax with Intel operand order and ARM's default register naming. Both engines resolve branches at the supplied virtual address. Both engines receive the V8 and M-class flags requested by each fixture. The original AT&T spellings, alternate operand ordering and offset-only display options are outside the text comparison. The target modes exclude 16-bit x86, ambiguous x86 mode combinations and skip-data pseudo-instructions. Counts for those cases are in `omissions.json`.
- The comparison checks status, size, numeric canonical ID, exact display, ordered operand types/values/access, x86 operand width, broadcast, zero masking, SAE and rounding, ARM shifts, vector lanes, memory alignment, condition, writeback, change-processor-state masks and barrier options, register read/write sets, flag updates, flow and direct targets. It translates ARM register names and expands register masks to Capstone's ordered list of explicit operands. Signed memory displacements and index subtraction use a common representation. The flow check derives labels from Capstone's control-flow groups, branch condition and destination. Capstone's raw register-access and flag results serve as the oracle, including its omissions. Rejected short x86 inputs that become decodable by appending zero bytes are classified as truncated.
- Focused controls cover forward/backward and indirect control flow, register-list returns, Thumb IT and ITE sequences, ARM/Thumb endianness, x86 prefix/ModRM/SIB fields, stack updates, invalid encodings and short inputs. The compiler corpus consists of the complete text sections of checksum, binary search and indirect-callback loops compiled for ARMv7 A32/T32, i686 and x86-64. Both engines' iterators run on each compiled stream, the six applicable upstream C iterator streams, and the multi-instruction controls. The test also samples 4,096 seeded inputs per mode, with four-byte ARM/Thumb inputs and 15-byte x86 windows.
- The compiler inputs and fixed corpus bytes are in `tests/reference/modes`. Regenerate them with `LLVM_OBJCOPY=/path/to/llvm-objcopy tools/modes/compile-corpus.sh`. The measured corpus used Apple Clang 21.0.0 and LLVM objcopy. All verification tools, reference bindings and upstream sources are outside the Rust runtime.

## Additional checks

The main harness ran on macOS 27.3 arm64 with Python 3.13.2 and PyYAML 6.0.2. The reference and Rust tools use their release builds. These additional checks exercise specific decoding spaces and the consuming application.

```sh
python3 tools/modes/exhaustive-thumb16.py --reference /Volumes/owc/capstone
python3 tools/modes/check_arm_simd_memory.py --strict
python3 tools/modes/check_arm_simd_immediate.py --strict
python3 tools/modes/check_arm_coprocessor.py --count 12000 --strict
python3 tools/modes/check_x86_coverage.py --random-count 250000 --strict
python3 tools/modes/check_veyra.py --veyra /path/to/Veyra --linker /path/to/ld.lld
```

- All 59,392 Thumb halfwords eligible for 16-bit decoding matched on status, ID and text in the default profile.
- The Advanced SIMD load/store sweep matched all 73,728 records, including 29,652 accepted instructions and 44,076 rejected encodings.
- The modified-immediate sweep matched all 49,152 Advanced SIMD and MVE examples across A32, Thumb and Thumb M-class. It includes 35,712 accepted instructions and 13,440 rejections.
- The six-profile ARM coprocessor sweep compared 72,000 encoding windows. All 29,489 windows decoded as a generic coprocessor instruction by either engine agreed on every compared field, including transfers that overlap SIMD instruction patterns.
- The x86 coverage sweep reached 14,182 of the 14,187 nonzero internal decode-table opcodes. Five internal prefix opcodes are consumed during instruction decoding. Public records matched for all 23,181 mode/opcode witnesses and 500,000 seeded random windows. Capstone decoded 278,820 of those random windows.
- The EVEX comparison follows Capstone’s public decorator fields. For example, the bytes `62 f1 6c d9 58 08` render a 1-to-16 broadcast and mark the predicate register as zeroing. Both APIs leave the operand broadcast count unset for this instruction.
- The Veyra integration test uses an isolated archive of commit `7b467f9b2b5bcaa99a316f74de2abd241b77da03` and a native Opstone decoder adapter. Its 30 pipeline cases, four AArch64 Opstone tests, seven unit tests and ARM mode matrix passed. The script expects a Cargo cache with Veyra's dependencies, Clang with ARMv7 support and LLD. It accepts explicit paths for the toolchain and Cargo cache.

## Measured compatibility

The run compared 42,568 source cases and streams from 37,783 unique mode/address/byte requests. Of those source rows, 37,374 matched on every compared field and 5,194 differed. Neither ARM nor x86 accepted an input rejected by the reference in this corpus. For 531 rejected A32 inputs and 178 rejected Thumb inputs, Opstone returned its distinct unsupported-family error. The following counts include the individual instructions in each corpus. Full-record matches require equality on every compared field and exact text. A matched rejection is included only in the final results file, outside the valid-instruction columns below.

| Corpus | Mode | Capstone valid | Both decoded | Text exact | Structured exact | Full record exact on valid inputs |
|---|---|---:|---:|---:|---:|---:|
| Compiled | A32 | 42 | 42 | 42 | 42 | 42 |
| Compiled | T16/T32 | 45 | 45 | 45 | 45 | 45 |
| Compiled | x86-32 | 125 | 125 | 125 | 125 | 125 |
| Compiled | x86-64 | 114 | 114 | 114 | 114 | 114 |
| Focused | A32 | 15 | 15 | 15 | 15 | 15 |
| Focused | T16/T32 | 18 | 18 | 18 | 18 | 18 |
| Focused | x86-32 | 6 | 6 | 6 | 6 | 6 |
| Focused | x86-64 | 13 | 13 | 13 | 13 | 13 |
| Upstream iterator | A32 | 12 | 12 | 12 | 12 | 12 |
| Upstream iterator | T16/T32 | 7 | 7 | 7 | 7 | 7 |
| Upstream iterator | x86-32 | 3 | 3 | 3 | 3 | 3 |
| Upstream iterator | x86-64 | 2 | 2 | 2 | 2 | 2 |
| Legacy .cs | A32 | 3,723 | 3,371 | 3,367 | 3,241 | 3,241 |
| Legacy .cs | T16/T32 | 5,861 | 4,546 | 4,498 | 4,473 | 4,462 |
| Legacy .cs | x86-32 | 1,038 | 1,038 | 1,038 | 1,038 | 1,038 |
| Legacy .cs | x86-64 | 1,707 | 1,707 | 1,707 | 1,707 | 1,707 |
| YAML | A32 | 3,841 | 3,480 | 3,476 | 3,330 | 3,330 |
| YAML | T16/T32 | 5,950 | 4,619 | 4,569 | 4,544 | 4,533 |
| YAML | x86-32 | 1,388 | 1,388 | 1,388 | 1,388 | 1,388 |
| YAML | x86-64 | 2,213 | 2,213 | 2,213 | 2,213 | 2,213 |
| Random | A32 | 3,558 | 3,021 | 3,021 | 2,905 | 2,905 |
| Random | T16/T32 | 3,878 | 3,856 | 3,856 | 3,855 | 3,855 |
| Random | x86-32 | 3,977 | 3,977 | 3,977 | 3,977 | 3,977 |
| Random | x86-64 | 3,567 | 3,567 | 3,567 | 3,567 | 3,567 |

This baseline included scalar IT and ITE stream controls. A later comparison covers VPT/VPST streams and the low-overhead loop and MVE memory families. [Thumb MVE results](thumb-mve.md)

| Mode | Most frequently missed mnemonics | Most frequent field differences on jointly decoded inputs |
|---|---|---|
| A32 | `vmul.i16` (26), `srsia` (24), `vmul.i32` (24), `vmrs` (18), `srsda` (16), `srsdb` (16) | `read` (332), `write` (51), `operand.shift` (44), `operand.access` (10) |
| T16/T32 | `le` (198), `vstrw.32` (116), `vldrw.u32` (110), `wls` (82), `vstrd.64` (71), `vldrd.u64` (68) | `text` (98), `operand.value` (72), `operand.access` (58), `write` (58) |
| x86-32 | None | None |
| x86-64 | None | None |

A full list of unimplemented mnemonics and their overlapping Capstone feature groups appears in `summary.json`. The corpus includes extension-heavy tests. Row counts weight the encoding examples supplied by upstream and do not estimate the frequency of instructions in an application.

The subsequent scalar-field sweep matched all 7,904 records for register-controlled shifts, status transfers, exception transfers, register-list carets and indexed vector multiply. [Scalar checks and register-access conventions](arm-scalar.md)

The subsequent Thumb check matched all 1,536 upstream records for the selected loop, predicate and transfer families. A further pass covers MVE comparisons, fixed-point conversions, reductions, widening shifts, rotations and lane transfers, A32 and Thumb DSP, and M-profile status registers. It matched 13,648 independently constructed arithmetic and register cases. [Thumb transfer and loop coverage](thumb-mve.md) · [Arithmetic results, remaining gaps and commands](arm-arithmetic.md)

The subsequent register-list and scalar extension pass decodes every valid A32 and Thumb fixture in both upstream suites. Six A32 direct BLX cases retain the documented SP/LR register-access difference. [Current fixture results and residual sampled gaps](arm-fixtures.md)

## Release throughput

The benchmark ran on an Apple M4 with macOS 27.3, Rust 1.101.0-nightly (41b321963), and Apple Clang 21.0.0. Both engines used full instruction detail and register access. Each mode used the complete compiler corpus described above at address `0x1000`. All instructions matched on the fields checked by the differential harness before timing. The table gives median millions of instructions per second over five samples of 4,000 passes per engine. The driver alternates engine order between samples.

| Mode | Instructions per pass | Opstone decode | Opstone format | Opstone end to end | Capstone decode | Capstone format | Capstone end to end |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A32 | 42 | 7.71 | 25.96 | 5.71 | 5.69 | 3.46 | 2.23 |
| Thumb | 45 | 8.18 | 26.46 | 6.32 | 4.31 | 3.98 | 2.03 |
| x86-32 | 125 | 6.00 | 33.59 | 4.83 | 12.85 | 10.07 | 5.86 |
| x86-64 | 114 | 5.98 | 38.39 | 4.93 | 13.49 | 11.15 | 5.59 |

Opstone builds a full structured record during decoding and renders that record to a reusable string. Capstone builds the internal instruction and initial mapping during decoding. Its formatting phase runs the printer and post-printer, completes operand detail and retrieves register access. The end-to-end columns time each engine’s normal iterator from bytes through text and register access. Decode and format timers exclude input I/O and snapshot preparation. These small compiler corpora measure hot code paths in the four default modes.

```sh
tools/modes/build-reference.sh /Volumes/owc/capstone
cargo build --locked --offline --release --examples
python3 tools/benchmark.py --mode new-modes --rounds 4000 --samples 5
```

Each mode’s JSON report in `target/mode-benchmark` records the corpus SHA-256, instruction count, elapsed times, and checksums for every sample. Use `--checkout` to select a different path for the pinned checkout. The AArch64 corpus uses the separate reference build and the same driver with `--mode a64`.

On the established 79-instruction AArch64 corpus, the same run measured Opstone at 3.23 million instructions/s for decode, 27.44 for formatting and 2.80 end to end. Capstone measured 7.28, 1.78 and 1.47 respectively. All 822,363 AArch64 public record comparisons and all 788,288 raw decoder comparisons matched after sharing the table interpreter with AArch32. [AArch64 corpus and verification procedure](verification.md)
