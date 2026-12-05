# Opstone progress and roadmap

**Status on 5 December 2026.** Opstone `bf4396d5cbf291bc15d1a086bc84ae3538e85355` is the verified engine pin for Veyra and the separately built Capstone 5.0.9 C library. All 18 release architectures ship in Rust. The core has zero Cargo dependencies and forbids unsafe code. Both artifact builds work offline from the checked-in tables. The C conformance jobs passed on macOS and Linux, with additional binary-client and API checks on Win64 and i686 Linux. [Stable C conformance](https://github.com/Veyra-rust/Opstone/actions/runs/47490766498) · [Windows and 32-bit Linux](https://github.com/Veyra-rust/Opstone/actions/runs/47490766551)

**Native Rust coverage.** AArch64 has a passing example for every opcode in the pinned decoder. All three x86 modes match the tested Intel and AT&T records. AArch32 matches all 42 ARM and 45 Thumb instructions in the compiler samples. It also decodes all 19,369 valid upstream A32 and Thumb fixture records. Six A32 records differ in register access.

The original AArch64, Intel x86 and compiled-stream baselines cover Opstone `c9a7507` against Capstone `3fac3cf`. The ARM fixture table includes the later scalar and Thumb changes. The library builds offline with zero Cargo dependencies. Opstone owns the Rust decoding and formatting code. The checked-in tables derive from attributed Capstone and LLVM sources. [Measured Opstone revision](https://github.com/Veyra-rust/Opstone/commit/c9a7507754681b9ecfea0cf63585596555b61788) · [Attribution](NOTICE)

## Build, verify and benchmark

Run from the repository root. The first three commands use the checked-in Rust sources and tables. The remaining commands use the reference checkout for differential tests and the release-mode AArch64 benchmark.

```sh
cargo build --release --locked --offline --lib --example probe
cargo test --locked --offline
cargo build --release --locked --offline --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
python3 capstone-ffi/tools/inventory.py
sh tools/build-reference.sh /path/to/capstone
python3 tools/benchmark.py --checkout /path/to/capstone --rounds 4000 --samples 5
```

The native AArch64 oracle uses `3fac3cfada378a610c23c39cc027df449c27f5be` from the supplied checkout's `next` branch. The stable C tests read tag 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. [AArch64 measurements](docs/results.md) · [Clean-build and differential commands](docs/verification.md) · [Stable C client checks](docs/compatibility.md)

## What ships today

| Area | Implemented | Verification |
| --- | --- | --- |
| Shared API | Decode one instruction at a virtual address or iterate over a byte slice. Read typed operands and register access directly, or render text separately. | All 326 instructions in the four compiled A32, Thumb and x86 streams matched on every compared field and on text. |
| AArch64, including ARM64e instructions | Base A64, pointer authentication, FP, NEON, SVE/SVE2, SME/SME2 and opt-in Apple encodings. Records preserve canonical and alias IDs. | All 6,815 decoder opcodes had a witness. All 822,363 public comparisons and 788,288 raw decoder comparisons matched. |
| x86-16, x86-32 and x86-64 | Intel and AT&T syntax, variable-length decoding, raw encoding details, operand and register access. | All 290,608 mode/syntax comparisons matched pinned Capstone 6. The stable C adapter matched acceptance, ID, size and text in all 1,550,709 release comparisons. [Native x86](docs/x86-syntax.md) · [Stable x86](docs/x86-stable.md) |
| SPARC and SPARC V9 | Typed register, branch and memory operands, condition codes, hints and aliases. | All 429,442 stable C requests matched, covering all 278 public IDs. [SPARC results](docs/sparc.md) |
| PowerPC | 32/64-bit, QPX and paired-single modes with branch aliases and register-number syntax. | All 381,550 stable C requests matched, covering all 1,314 emitted IDs. [Coverage and throughput](docs/powerpc.md) |
| Motorola 68000 family | All six CPU profiles, extension words, effective addresses and FPU operands. | All 2,539,360 stable C requests matched. All 256 IDs the release can emit have witnesses. The other 118 header names have no output path. [Witnesses and source audit](docs/m68k.md) |
| SystemZ | Two-, four- and six-byte formats, including vector, length-bearing memory and PC-relative operands. | All 461,578 stable C requests matched with a witness for all 2,074 emitted public IDs. [Results](docs/systemz.md) |
| TriCore | Seven profiles from TC1.1 through TC1.6.2, including mixed 16- and 32-bit instructions. | All 925,614 stable C requests matched, covering all 390 public IDs. [Results and fixture differences](docs/tricore.md) |
| TMS320C64x | Both byte orders, register pairs, predicates, parallel issue and detailed functional-unit information. | 337,184 stable C requests matched across all 144 public IDs, including detail-off decoding. [Results and throughput](docs/tms320c64x.md) |
| MIPS | Both endian modes, MIPS32/64, MIPS II/III, Release 6 and microMIPS. | All 540,748 stable C requests matched, including 1,150 upstream fixture instructions. The release accepts 609 of its 625 public IDs in the supported modes. [Measured coverage and timings](docs/mips.md) |
| SuperH | SH1 through SH4A, including extended SH2A words and FPU/DSP operation details. | All 3,461,080 stable C requests matched, covering all 158 public instruction IDs. [SuperH results](docs/sh.md) |
| M680X | Ten CPU profiles, opcode overlays, indexed postbytes and native register-access records. | All 138,966 stable C requests matched. [M680X results and timings](docs/m680x.md) |
| XCore | Two- and four-byte instructions, packed register operands and stable memory detail. | All 590,520 stable C requests matched, with witnesses for all 120 public IDs. [XCore results and timings](docs/xcore.md) |
| RISC-V | RV32 and RV64, with optional compressed instructions. Separate immediate, register and memory operands and stable instruction aliases. | All 713,396 stable C requests matched across all 272 public IDs. [RISC-V results](docs/riscv.md) |
| Classic and extended BPF | Both byte orders, typed packet and scratch memory operands, double-width constants and direct targets. | All 525,306 cases matched on defined fields. The standard C build matched 438,504 raw records. [BPF results](docs/bpf.md) |
| WebAssembly | 172 opcodes, variable-length and fixed-width operands, memory immediates and branch tables. | 71,682 exact stable C API comparisons, including partial memory operands, and 99 matching compiler-generated stream records. [Coverage and performance](docs/wasm.md) |
| EVM | The 135 allocated opcodes in the stable reference, PUSH1 through PUSH32, stack effects, groups and static fees. | All 53,760 requests matched, including 29,388 rejects and cursor and record lengths for long pushes. [EVM results](docs/evm.md) |
| MOS65XX | 6502, 65C02, W65C02 and 65816. Configurable M/X widths, typed operands, ordered register effects and Motorola hex syntax. | 106,516 stable C API comparisons matched 5.0.9, including all opcode bytes, truncated buffers and option changes. [Coverage and performance](docs/mos65xx.md) |
| AArch32 in ARM and Thumb state | Little- and big-endian input, scalar and vector operands, ARM/Thumb branches and per-stream Thumb IT predicates. | All 59,392 candidate 16-bit Thumb encodings matched on acceptance, size, ID and text in the default profile. The broader ARM and Thumb results below include structured detail. |

The exact AArch64 and multi-mode checks use different corpora. Each report records which fields were compared, how rejections were counted and how to reproduce the run. [AArch64 coverage](docs/results.md) · [ARM, Thumb and x86 coverage](docs/multimode-results.md)

## ARM and Thumb fixture coverage

The following counts use valid ARM and Thumb records in the native reference's legacy and YAML fixtures at the pinned Capstone 6 revision. An exact record agrees on structure and text. Mutated inputs and whole streams have separate reports.

| Mode | Valid in Capstone 6 | Exact records | Both decoded, fields or text differ | Opstone did not decode |
| --- | ---: | ---: | ---: | ---: |
| A32 | 7,561 | 7,555 | 6 | 0 |
| Thumb and Thumb-2 | 11,808 | 11,808 | 0 | 0 |

The scalar suite matched all 7,904 cases for register-controlled shifts, indexed multiply, status transfers and exception transfers. Thumb matched all 1,536 upstream records in the selected loop, predicate and transfer families, plus 33,964 focused requests across both byte orders. A later arithmetic and system-register sweep matched 13,648 of 13,648 cases. All 19,369 texts matched. The six A32 differences concern direct BLX, where Opstone reports a stack-pointer read and link-register write. Independent encoding sweeps matched all 3,923 register-list cases and 9,072 scalar-extension cases. [Fixture results and remaining sampled gaps](docs/arm-fixtures.md) [A32 field checks](docs/arm-scalar.md) · [Thumb stream tests](docs/thumb-mve.md) · [Arithmetic coverage and remaining families](docs/arm-arithmetic.md)

Two seeded runs also matched acceptance and text on 40,960 instruction windows. The 176 structured differences were direct A32 BLX register sets. A further 13,930 encoding-boundary cases matched, including 2,285 rejected inputs. [Seeds, commands and per-mode counts](docs/arm-fixtures.md)

## Veyra integration

**Veyra-ready for all six modes.** The production patch targets Veyra `38a82e0` and pins Opstone `bf4396d`. This pair passed all 42 Rust tests, the linked compiler matrix, ARM/Thumb interworking, Mach-O and the local macOS CoreVideo regression. Ubuntu CI exercised ARM64, ARM64e, x86, x86-64, ARM32 and Thumb from the packaged CLI in a clean container with Capstone absent. Both the locked dependency and the local checkout passed. The patch is ready for downstream review. [Patch and reproduction commands](docs/veyra.md) · [Clean-host CI and package artifacts](https://github.com/Veyra-rust/Opstone/actions/runs/47490766549)

## Proposed milestones

| Priority | Work remaining | How to verify completion |
| --- | --- | --- |
| Next · A32 and Thumb detail | Continue testing accepted encodings beyond the fixtures and retain regression coverage for the documented direct BLX convention. Record upstream differences in register or predicate metadata with minimal examples. | Compare types, values, register access, text and stream effects independently. |
| Next · ARM encoding coverage | Expand independent encoding and program samples beyond the two measured seeds. | Rerun both endian modes, the original fixture streams and encoding-boundary mutations for each family. |
| Downstream · Veyra adoption | Review and land the verified six-mode default patch in Veyra. | Run Veyra’s integration checks again at the revision selected for adoption. |
| Performance · x86 decoding | Profile operand decoding and register-access construction on x86. On the Apple M4 compiler corpus, x86-64 delivered 4.93 million instructions/s end to end against Capstone’s 5.59 million. | Publish before-and-after decode, format and end-to-end medians on the same corpus and settings. Repeat the opcode and seeded-input comparisons after each optimization. |
| Stable regression coverage | Preserve exact witnesses for all assignable ARM, ARM64 and x86 public IDs as the code changes. Add independent representative streams for new downstream uses. | Run the field, mode, callback and original-client checks on the supported hosts. |

The priority order is a proposal. A new measurement should name the Opstone and Capstone commits, update both ARM fixture rows from the same run, and link the report that supports the change. [Verification commands](docs/verification.md) · [Multi-mode benchmarks](docs/multimode-results.md#release-throughput) · [BPF, RISC-V and EVM benchmarks](docs/portable-benchmarks.md)

## Reuse for another architecture

The shared Rust iterator, virtual-address tracking, typed decode errors and independent formatter already serve fixed- and variable-width instruction sets. The same C comparison client can exercise two libraries and report operand, text and cursor differences separately. Keep opcode selection, stream state and register semantics in each backend. Thumb predication and x86 mode-dependent register names both required architecture-specific state or rules. Preserve separate witnesses for numeric IDs and for printed aliases when adding the next backend. [Backend API](src/lib.rs) · [Verification](docs/verification.md)

## Standalone replacement work

The separately built C library targets Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. All 18 of its architectures now decode and the library reports support for the aggregate architecture query. On arm64 macOS, 378 ABI layout comparisons passed and an unchanged executable linked to 5.0.9 ran against the Rust shared library. All 55 unmodified C client/configuration pairs and the Opstone C controls matched the pinned library. Twenty-three original Python scripts matched byte for byte, including the aggregate suite. SuperH’s original Python example reaches the same attribute error with both libraries. Correcting its size-field access produced 175 matching lines.

The stable C adapter decoded all 12,836 upstream ARM64, ARM and x86 fixture rows. All 12,836 matched both text fields. Against the ordinary C build, 12,828 matched every measured field. ARM64 matched all 4,400 fixtures, ARM matched all 5,691, and x86 matched 2,737 of 2,745. The stable ARM64 inventory found exact witnesses for all 1,265 assignable IDs and accounts for the remaining 23 declared IDs. Across the expanded and held-out ARM64 samples, all 993,728 records matched, including both public writeback flags. With automatic zero initialization of local variables in the same C sources, x86 matched all 2,745 rows. A further 10,091 ARM/ARM64 comparisons passed with high addresses, reversed byte order and rendering options. The shim honors allocation and free callbacks for public handles and instruction records. Win64 MSVC and i686 Linux also passed the public-layout and unmodified-binary checks. The full release build is the compatibility target. The ordinary C compiler leaves some x86 and BPF fields unspecified, and reserved SH encodings and out-of-range TriCore register queries have documented bounds. The native Rust API deliberately retains the direct A32 BLX convention described above. [Host CI](https://github.com/Veyra-rust/Opstone/actions/runs/47490766551) · [ARM64 ID coverage](docs/arm64-stable.md) · [Stable inventory and commands](docs/compatibility.md)

All 449 assignable ARM instruction IDs have exact witnesses in a 264,676-request stable selector run. The other 22 names in the public enum have no assignment in the release. The stable ARM adapter matched all 122,944 requests in the standard sweep and all 581,696 in the second run. Both runs compare public records through bulk and iterator APIs across 16 profile and byte-order combinations. The two runs share their focused inputs. [ARM and Thumb results](docs/arm-stable.md)

The allocator probe matched 111 lifecycle observations across all 18 backends. A 17-architecture instruction run matched all 10,287,352 queries, including 16,442,781 allocation calls and 11,489,264 formatter calls. The separate ARM64 run matched all 1,895,360 queries with both callbacks enabled. The lifecycle suite also covers replacement of compatible callback tables while handles and instruction storage are live, including a callback that changes the formatter during an instruction. [Allocator behavior](docs/stable-allocator.md)

The aggregate C API comparison matched 1,580,125 observations, including 227,456 decode requests across all 1,777 architecture and mode combinations accepted by the release, and 898,825 name queries. Additional checks cover caller-owned iterator slots and Thumb predicates carried between bulk and iterator calls. [Public API inventory](docs/stable-public-inventory.md)

The stable x86 sweep reached 14,182 instruction opcodes across 16-, 32- and 64-bit modes and Intel, AT&T and MASM syntax. All 1,514 assignable public IDs have a matching detailed witness. All 1,550,709 comparisons matched a zero-initialized build of the release. The ordinary Apple Clang build matched 1,465,068 complete records and every status, ID, size and text field. The remaining differences came from unset access bytes, BNDMK width and far-branch encoded immediate size, including their effects on register lists. The native x86 suite retained 290,608 exact comparisons against the pinned Capstone 6 build. [Stable x86 results and reproduction](docs/x86-stable.md)

The callback comparisons now cover all 18 released backends. They check the format string, promoted arguments, buffer capacity and output substitutions made by the caller. The x86 comparison covers 1,595,040 requests across all three word sizes and Intel, AT&T and MASM syntax. ARM64 matched 3,992,512 custom-printer requests. ARM matched all 182,112 official fixture requests and all 598,900 requests in the follow-up selector and seeded comparison, including the stock and custom formatter outputs. At 60,000 seeded windows per mode, all 2,134,900 requests matched, including 1,836,976 accepted instructions. The 18 mode/encoding pairs exposed by this run now have dedicated regression cases. [Callback results](docs/formatter-callbacks.md)
