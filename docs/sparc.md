# SPARC

The native SPARC backend follows Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. It reads four-byte big-endian instructions. The stable C adapter accepts mode zero, `CS_MODE_V9`, `CS_MODE_BIG_ENDIAN`, and their combination. All four configurations use big-endian instructions and enable the V9, VIS, VIS2 and VIS3 decoder predicates. The V8/V9 setting is available to the alias formatter.

```rust
use opstone::{sparc::{InstructionId, Sparc}, Backend};

let i = Sparc::default().decode_one(&0xd44e0016u32.to_be_bytes(), 0x1000).unwrap();
assert_eq!(i.id, InstructionId::LDSB);
assert_eq!(i.to_string(), "ldsb [%i0+%l6], %o2");
```

Records contain public IDs, typed operands, PC-resolved branch and call targets, condition codes, prediction and annul hints, groups, and implicit register metadata. Memory operands carry a base, an optional index and a signed displacement. The stable aggregate `cs_regs_access` query returns `CS_ERR_ARCH`. The release's RDY leaf emits the literal `%y, ` including its trailing space, records an implicit Y read, and produces zero explicit operands. Opstone preserves all three fields.

The generator reads the pinned decoder, assembler writer, alias predicates, register classes and metadata from Git. Its 71 operand programs and fixed-width decision table run in safe Rust. SPARC and MIPS share legacy bytecode relocation, operand-program extraction and alias-rule generation. Both also share the Rust raw operand representation and alias predicate evaluator. [Generator](../tools/stable/gen_sparc.py) · [Native backend](../src/sparc/mod.rs) · [Attribution](../NOTICE)

## Verification

Both engines matched all **429,442 public requests**, including **274,684 accepted requests** and **all 278 public IDs**. Each case ran through the original headers and both allocating and iterator APIs. Comparisons cover exact text, IDs, size, PC, bytes, names, groups, typed operands, condition code, hints, implicit register lists, operand queries, failed access-query status, remaining bytes and next PC.

| Input | Requests | Accepted |
| --- | ---: | ---: |
| Ten official MC fixture files | 514 | 514 |
| Decoder-leaf patterns | 12,504 | 12,008 |
| Opcode and register selectors | 301,056 | 193,976 |
| Branch conditions, hints and displacements | 81,920 | 50,240 |
| Seeded words | 32,768 | 17,394 |
| Focused aliases | 40 | 40 |
| Mixed streams, truncation and skip-data | 640 | 512 |

Each engine matched 236 of the 257 official assembly strings literally. All 257 matched after normalizing numeric spelling, whitespace and the sign separator in memory expressions. The release engines matched each other's unnormalized text on every request. Controls also check all four open modes, syntax options and mode changes. The 32-bit encoding space is sampled. [Differential harness](../capstone-ffi/tools/check_sparc.py)

## Release measurements

The corpus contains one reference-selected instruction per public ID, totaling 278 instructions in 1,112 bytes. Its SHA-256 is `ba6d4ca53eef4adcdfe6ee524e566411960c887c2730f20805d41f83f2f86f73`. Each sample processed 417,000 instructions on macOS 27.3 arm64. Rates are the median of five samples after one warm-up. The C measurements run the same full-detail iterator client. The native format phase renders previously decoded records.

| API | Decode, million insn/s | Format, million insn/s | Combined, million insn/s |
| --- | ---: | ---: | ---: |
| Native Rust | 3.75 | 25.18 | 3.21 |
| Opstone stable C iterator | — | — | 1.47 |
| Reference C iterator | — | — | 3.45 |

```sh
cargo test --locked --offline --test sparc --test mips
python3 tools/stable/gen_sparc.py /path/to/capstone --check
python3 tools/stable/gen_mips.py /path/to/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --locked --offline --release --manifest-path capstone-ffi/Cargo.toml \
  --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_sparc.py
cargo build --locked --offline --release --example probe
python3 capstone-ffi/tools/benchmark_sparc.py --rounds 1500 --samples 5
```
