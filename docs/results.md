# AArch64 results

Measured on 5 December 2026 against Capstone commit `3fac3cfada378a610c23c39cc027df449c27f5be`. The supplied checkout was on `next`, also its local `origin/HEAD`. It had no ref named `main`. The checkout was clean before and after verification.

## Differential compatibility

| Input set | Instruction inputs | Decoded by both | Rejected by both | Exact records or error statuses |
|---|---:|---:|---:|---:|
| Active upstream YAML | 34,958 | 34,958 | 0 | 34,958 |
| Upstream-skipped YAML | 8 | 8 | 0 | 8 |
| Legacy AArch64 `.cs` | 27,767 | 27,659 | 108 | 27,767 |
| Upstream integration stream (`test_iter.c` at 0x1000) | 17 | 17 | 0 | 17 |
| Focused cases | 46 | 40 | 6 | 46 |
| Active YAML with canonical operand details | 34,958 | 34,958 | 0 | 34,958 |
| Active YAML relocated with alternate options | 34,958 | 34,958 | 0 | 34,958 |
| Seeded random words | 65,536 | 24,663 | 40,873 | 65,536 |

Across 198,248 comparisons, all 142,354 distinct address/options/bytes requests matched on the public fields checked. All 34,958 active YAML assembly expectations also matched after fixture normalization. The eight skipped expectations differ from both engines for the upstream skip reasons. The legacy count excludes four out-of-range integer literals that cannot represent AArch64 words. Capstone's own Python runner passed 34,918 AArch64 test cases in 1,016 YAML files and honored eight skips. Some cases contain several instructions.

Mismatch counts were zero for decode status, canonical and alias IDs, size, illegal flag, ordered register reads and writes, operand count, type, value, access, shift, extension, arrangement, lane, vector and register-list markers, condition, flag updates, writeback, post-index, mnemonic and operand text. Coverage counts apply to the pinned implementation and tested input space. The exact reproduction commands and corpus construction are in [verification.md](verification.md).

All 788,288 raw decoder comparisons matched on status, internal opcode and raw register/immediate operands. This included 518,442 decoded words, of which 5,007 were soft failures, and 269,846 rejected words. The additional mutated-word suite exercised all 6,815 decoder-leaf opcodes. All 822,363 public comparisons matched, including 552,517 valid instructions and 269,846 rejections. Every leaf had a witness, covering base A64, FP, NEON, SVE, SVE2, SME, SME2 and the opt-in Apple extensions. The four billion possible 32-bit words include operand combinations beyond this sample.

## Throughput

The host was an Apple M4 (4 performance and 6 efficiency cores, 16 GB memory) on macOS 27.3 build 26C5056a, Darwin 27.3.0 arm64. The Rust release build used rustc 1.101.0-nightly `41b321963`, LLVM 24.0.0. The CMake 4.1.2 release build used Apple Clang 21.0.0 `clang-2100.4.1.1` with native arm64 output. Full detail, alias detail and default assembly syntax were enabled for both. Each of the 79 static instructions in the compiled workload returned matching records before timing.

Median throughput is in millions of instructions per second. Each of the five samples contains 4,000 passes and 316,000 instructions.

| Engine | Decode | Format | End to end |
|---|---:|---:|---:|
| Capstone C | 4.628 | 1.374 | 1.019 |
| Opstone Rust | 1.662 | 14.093 | 1.400 |

Capstone completes operand detail and register access in its formatting phase. Opstone constructs the complete record during decode. The end-to-end columns cover both structured data and text. The separate phases use the respective internal boundaries documented in [verification.md](verification.md).

The individual samples show the run-to-run variation on this host, in millions of instructions per second.

| Engine and phase | 1 | 2 | 3 | 4 | 5 |
|---|---:|---:|---:|---:|---:|
| Capstone decode | 5.416 | 4.628 | 5.457 | 2.814 | 3.870 |
| Capstone format | 1.569 | 1.374 | 1.643 | 0.984 | 0.963 |
| Capstone total | 1.019 | 1.142 | 1.279 | 0.708 | 0.583 |
| Opstone decode | 1.662 | 1.303 | 2.637 | 2.078 | 1.345 |
| Opstone format | 13.780 | 16.543 | 22.354 | 14.093 | 6.081 |
| Opstone total | 1.400 | 1.644 | 2.018 | 1.158 | 1.230 |

Corpus SHA-256 `0f9e2e0de85a37276091a89c97f3991728a0b02452b4cda0a2ce312e7610d615`. Run `python3 tools/benchmark.py --rounds 4000 --samples 5` after building both release probes to regenerate the JSON with unrounded times.

## Release benchmark at the Veyra pin

On 5 December 2026 the paired benchmark was repeated at Opstone `bf4396d5cbf291bc15d1a086bc84ae3538e85355` against the native AArch64 reference `3fac3cfada378a610c23c39cc027df449c27f5be`. Both engines returned identical records for the same 79-instruction, 316-byte corpus before timing. This run used the Apple M4, compiler and OS versions described above, with five samples of 4,000 rounds. Engine order alternated between samples. The table gives median millions of instructions per second.

| Engine | Decode | Format | End to end |
| --- | ---: | ---: | ---: |
| Opstone Rust | 3.652 | 30.334 | 3.220 |
| Capstone C | 8.325 | 2.095 | 1.634 |

Capstone completed the decode phase faster. Opstone rendered predecoded instructions faster and delivered the higher end-to-end rate on this corpus. The full-detail work falls in different phases in the two engines. Reproduce the paired measurement with `python3 tools/benchmark.py --rounds 4000 --samples 5` after building both probes. [Build commands and timing boundaries](verification.md)
