# Opstone progress and roadmap

**Status on 5 December 2026.** Opstone ships three native Rust backends. AArch64 has a passing example for every opcode in the pinned decoder. Both x86 modes match the tested Intel-syntax records. AArch32 matches all 42 ARM and 45 Thumb instructions in the compiler samples. Its largest remaining coverage gap is Thumb-2.

The measurements below cover Opstone `c9a7507` against Capstone `3fac3cf`. The library builds offline with zero Cargo dependencies. Opstone owns the Rust decoding and formatting code. The checked-in tables derive from attributed Capstone and LLVM sources. [Measured Opstone revision](https://github.com/speedyfriend433/Opstone/commit/c9a7507754681b9ecfea0cf63585596555b61788) · [Attribution](NOTICE)

## What ships today

| Area | Implemented | Verification |
| --- | --- | --- |
| Shared API | Decode one instruction at a virtual address or iterate over a byte slice. Read typed operands and register access directly, or render text separately. | All 326 instructions in the four compiled A32, Thumb and x86 streams matched on every compared field and on text. |
| AArch64, including ARM64e instructions | Base A64, pointer authentication, FP, NEON, SVE/SVE2, SME/SME2 and opt-in Apple encodings. Records preserve canonical and alias IDs. | All 6,815 decoder opcodes had a witness. All 822,363 public comparisons and 788,288 raw decoder comparisons matched. |
| x86-32 and x86-64 | Variable-length decoding, Intel formatting, branch targets, register access and EVEX operand details. | All 6,346 valid upstream fixture records, 23,181 mode/opcode examples and 500,000 seeded input windows matched. |
| AArch32 in ARM and Thumb state | Little- and big-endian input, scalar and vector operands, ARM/Thumb branches and per-stream Thumb IT predicates. | All 59,392 candidate 16-bit Thumb encodings matched on acceptance, size, ID and text in the default profile. The broader ARM and Thumb results below include structured detail. |

The exact AArch64 and multi-mode checks use different corpora. Each report records which fields were compared, how rejections were counted and how to reproduce the run. [AArch64 coverage](docs/results.md) · [ARM, Thumb and x86 coverage](docs/multimode-results.md)

## Where ARM compatibility is partial

These counts combine valid upstream YAML and legacy fixture rows. A full match requires agreement on both structured fields and formatted text.

| Mode | Valid in Capstone | Full match | Both decoded, fields or text differ | Opstone did not decode |
| --- | ---: | ---: | ---: | ---: |
| A32 | 7,564 | 6,571 | 280 | 713 |
| Thumb and Thumb-2 | 11,811 | 8,995 | 170 | 2,646 |

In A32, the same assembly can carry different metadata. For `add r1, r2, r3, lsl r4`, Capstone reports reads of `r2` and `r3`. Opstone also reports the shift-count register `r4`. In Thumb-2, missing instructions account for most of the gap. Upstream examples frequently exercise low-overhead loops and M-profile Vector Extension (MVE) loads and stores. [Field differences and missing families](docs/multimode-results.md#measured-compatibility)

## Veyra integration

Veyra revision `7b467f9` routes ARM64 and ARM64e through Opstone and the other four modes through its legacy Capstone decoder. An isolated build of that revision used an Opstone adapter for all six modes with Capstone disabled. All 41 Rust tests passed, along with the ARM/Thumb interworking checks for predicates, mapped data, veneers and calls that switch instruction state. [Veyra decoder at the tested revision](https://github.com/speedyfriend433/Veyra/blob/7b467f9b2b5bcaa99a316f74de2abd241b77da03/src/decode.rs) · [Reproduce the integration check](tools/modes/check_veyra.py)

## Proposed milestones

| Priority | Work remaining | How to verify completion |
| --- | --- | --- |
| Next · A32 records | Resolve read/write and shift differences. Add missing forms of vector multiply, status-register transfers and store-return-state instructions. | Compare the affected fixture rows by ID, operand, access, register set and text. Record any intentionally different semantics with an encoding and a regression test. |
| Next · Thumb-2 coverage | Implement missing low-overhead loop forms such as `wls` and `le`, MVE vector loads and stores, and VPT/VPST vector predication across successive instructions. | Check branch targets, vector addressing and predicated instruction sequences against the reference. Rerun the narrow Thumb sweep to catch regressions in existing IT behavior. |
| Downstream · Veyra adoption | Migrate x86-32 and x86-64 first. Retain the ARM32 and Thumb fallback for unverified families, including those that decode with different metadata. | Run Veyra’s pipeline tests on the adopted revision. Before retiring either ARM fallback, compare the records its lifter consumes on representative binaries and rerun the interworking matrix. |
| Performance · x86 decoding | Profile operand decoding and register-access construction on x86. On the Apple M4 compiler corpus, x86-64 delivered 4.93 million instructions/s end to end against Capstone’s 5.59 million. | Publish before-and-after decode, format and end-to-end medians on the same corpus and settings. Repeat the opcode and seeded-input comparisons after each optimization. |
| Later · another architecture | Choose the next instruction set from a concrete consumer workload. Reuse the backend trait, stream iterator, typed errors, formatting interface and differential harness. | Deliver one native backend that builds offline, with pinned reference inputs, field-level fixture results, explicit coverage gaps and a release benchmark. |

The priority order is a proposal. A new measurement should name the Opstone and Capstone commits, update both ARM fixture rows from the same run, and link the report that supports the change. [Verification commands](docs/verification.md) · [Multi-mode benchmarks](docs/multimode-results.md#release-throughput)

## Standalone replacement work

The Veyra integration now targets `8ae6100`. The reviewable patch corrects stack writeback translation and makes all six modes use Opstone by default. Local verification includes the full linked compiler matrix, ordered push/pop IR effects, Mach-O and the local CoreVideo case, alongside the Rust suite and package tests. The full C compatibility target is Capstone 5.0.9. The architecture figures above describe the native Capstone 6 baseline at `c9a7507`. [Patch, pins and verification](docs/veyra.md)
