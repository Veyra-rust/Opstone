# Infineon TriCore

`TriCore(Profile::Tc162)` decodes mixed 16- and 32-bit instruction streams. The native API supports TC1.1, TC1.2, TC1.3, TC1.3.1, TC1.6, TC1.6.1, TC1.6.2 and the common-table mode. It reports instruction IDs, typed operands, memory displacements, access flags, groups, register arrays and flag updates. Formatting runs on the decoded record. The C adapter implements the release's little-endian mode mask, two-byte skip-data stride, public name queries and ordered register-access arrays. [Rust backend](../src/tricore/mod.rs) · [C adapter](../capstone-ffi/src/tricore.rs)

## Pinned inputs and generation

The development-only generator exports all 1,024 distinct decoder leaves from Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. It validates the TableGen decision bytecode, reads register classes, exports symbolic assembly-writer selections and recovers the bit slices used by each fixed opcode and operand descriptor. It checks each shape against 16 additional deterministic mixed inputs. The tables contain 112 distinct operand shapes. Runtime decoding, operand construction and formatting use Rust and the checked-in tables. [Generator](../tools/stable/gen_tricore.py) · [Attribution and licenses](../NOTICE)

## Compatibility

All **925,614 public API comparisons matched** the genuine stable library, including 585,700 successful requests and all 390 public instruction IDs. The C harness calls both allocation-based disassembly and the iterator, checking boundaries, exact text, IDs and names, typed operands and access, implicit registers, register-access queries, groups and flag updates. It also exercises default/combined profile bits, low and wrapping PCs, detail off, skip-data and trailing bytes. [Corpus runner](../capstone-ffi/tools/check_tricore.py)

| Corpus | API comparisons | With instructions |
| --- | ---: | ---: |
| 10,539 instructions in 18 upstream files | 21,078 | 21,078 |
| Decision-table examples and operand variations | 98,280 | 78,976 |
| Complete 16-bit instruction space across tested profile values | 589,824 | 389,376 |
| Seeded 32-bit instruction words | 216,000 | 95,934 |
| Stream prefixes and skip-data | 432 | 336 |

The text in 8,657 of the 10,539 fixture rows agrees literally with the release binary after input whitespace normalization. The remaining 1,882 include hexadecimal spellings of small decimal operands and negative spellings of 32-bit targets. Opstone matches the binary on all 10,539. The corpus samples 32-bit words and therefore does not establish exhaustive 32-bit equivalence. The unmodified stable Python test produced identical output on both implementations.

## Release throughput

The corpus contains the first 512 disassembled instructions from each of the two pinned ADC firmware fixtures and the Bluetooth RFCOMM fixture. The combined stream is 5,138 bytes with SHA-256 `5d019832fdf87f82045b08e1c857104dd837276c683d691ead13dcf2ff9ba05d`. Measurements used an Apple M4 arm64 on macOS 27.3, release Rust builds and the stable release reference. Each of five measured samples followed a warm-up and processed 768,000 detailed instructions.

| Engine | Decode, million insn/s | Format, million insn/s | Combined, million insn/s |
| --- | ---: | ---: | ---: |
| Native Rust | 5.70 | 24.08 | 4.60 |
| Opstone stable C iterator | — | — | 1.97 |
| Capstone stable C iterator | — | — | 3.31 |

```sh
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
python3 tools/stable/gen_tricore.py /path/to/capstone --check
cargo test --locked --offline --test tricore
cargo build --release --locked --offline --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_tricore.py
cargo build --release --offline --locked --example probe
python3 capstone-ffi/tools/benchmark_tricore.py --rounds 500 --samples 5
```
