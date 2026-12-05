# PowerPC

The PowerPC backend follows Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. It reads four-byte instructions in either byte order. The public mode accepts the 32-bit and 64-bit flags, QPX and paired-single. Both width flags select the same base instruction table. With both extension flags, the release tries QPX followed by the base table.

```rust
use opstone::{powerpc::{InstructionId, Mode, Operand, PowerPc, Register}, Backend, Endian};

let isa = PowerPc::new(Mode::PPC64, Endian::Big);
let i = isa.decode_one(&0x8064fff0u32.to_be_bytes(), 0x1000).unwrap();
assert_eq!(i.id, InstructionId::LWZ);
assert_eq!(i.operands[1], Operand::Memory { base: Register::R4, displacement: -16 });
assert_eq!(i.to_string(), "lwz r3, -0x10(r4)");
```

`Instruction` exposes the displayed alias ID, branch condition and hint, CR0 updates, implicit register accesses and groups. `encoding_name()` identifies the underlying opcode. `write_operands` accepts conventional or numeric register syntax. The stable C adapter fills `cs_ppc` and honors `CS_OPT_SYNTAX_NOREGNAME`. Aggregate `cs_regs_access` returns `CS_ERR_ARCH`, as in the release. Structured register and memory operands are available in either interface.

## Source and generation

The generator reads the pinned Git object, verifies the decoder bytecode, extracts 219 operand programs and expands printer and alias programs into immutable Rust tables. Its temporary C executable extracts literal assembly templates and register spellings at generation time. Normal builds use the checked-in data and need only Rust. The decoder interprets shared TableGen bytecode, constructs registers and scaled immediates, applies the selected alias and emits structured operands. It resolves PC-relative branches using signed offsets and wrapping 64-bit virtual addresses. [Generator](../tools/stable/gen_powerpc.py) · [Source notices](../NOTICE)

## Differential results

Both public C APIs matched the reference on **381,550 of 381,550 requests**. Of these, 358,866 produced instructions or skip-data records. The C client checks bytes, ID, text, operands, implicit registers, groups, branch fields, CR0 updates, operand queries, failure status, trailing bytes and next address. Each request runs through bulk and iterator decoding. Cases cover 12 mode combinations, decision-table leaves, all branch options and condition-register bits, 10-bit special-register selectors, trap forms, record-bit aliases, random words, truncated buffers and mixed streams. Separate Rust tests exercise the native API. [Differential corpus](../capstone-ffi/tools/check_powerpc.py) · [Native tests](../tests/powerpc.rs)

All 639 upstream MC rows matched between the engines. Against the fixture text, 380 matched literally and all 639 matched after normalizing whitespace, immediate spelling and register prefixes. All **1,314 public IDs reachable through the released modes and alias precedence** appeared in the corpus. The coverage audit intersects the three enabled decoder tables with their opcode-to-ID mappings and alias outputs. It checks that the exact resulting set appears in the reference records.

The public header declares 1,726 instruction IDs. Of the 412 outside the observed set, 390 lack an output path through the enabled decoder tables and aliases. A further 22 branch IDs occur in the generated layouts, but the earlier conditional branch formatter always chooses a different alias. These include `bc`, `bca`, `bcl`, `bcla`, `bclr`, `bclrl`, and eight forms each of `bf` and `bt`. The release rejects `CS_MODE_SPE` and `CS_MODE_BOOKE` at its public entry points. Its 248 SPE-only decoder leaves are outside those modes. The corpus samples the 32-bit word space.

The stable iterator reproduces an upstream slot-reuse effect. Hand-written shift, move and cache aliases can inherit the previous displayed mnemonic’s dot or hint marker in `cs_ppc`. Native single-instruction records start with fresh metadata. Branch aliases using a condition expression such as `4*cr6+gt` also receive the plus hint in 5.0.9.

## Release measurements

The benchmark concatenates all 639 official fixture encodings in sorted file order, totaling 2,556 bytes with SHA-256 `99d0e30a1e2616f891c3967fb08270f81d98c6650f473833a847604fca94a28f`. Each sample processes 958,500 instructions, with one warm-up and seven measured samples. Both C measurements use the same full-detail iterator client and checksum. Native formatting renders predecoded records. The host ran macOS 27.3 arm64, Rust 1.101.0-nightly and Apple Clang 21.0.0.

| API | Decode, million insn/s | Format, million insn/s | Combined, million insn/s |
| --- | ---: | ---: | ---: |
| Native Rust | 3.72 | 30.61 | 3.31 |
| Opstone stable C iterator | — | — | 1.12 |
| Reference C iterator | — | — | 1.63 |

```sh
cargo test --locked --offline --test powerpc
python3 tools/stable/gen_powerpc.py /path/to/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --locked --offline --release --manifest-path capstone-ffi/Cargo.toml \
  --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_powerpc.py
cargo build --locked --offline --release --example probe
python3 capstone-ffi/tools/benchmark_powerpc.py --rounds 1500 --samples 7
```
