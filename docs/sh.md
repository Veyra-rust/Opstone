# SuperH

The Rust backend decodes SH1, SH2, SH2A, SH3, SH4 and SH4A with selectable byte order, FPU and DSP. Its 256-slot dispatcher and operand programs derive from the SuperH backend by Yoshinori Sato in Capstone 5.0.9, commit `022575848782a4801fd150fdbc927effcbca0864`. The generator preprocesses the pinned operand recipes and parses their restricted arithmetic, branching and table lookups. It writes deterministic Rust source. The shipped decoder builds offline without a C compiler, Python, Capstone or FFI. [Generator](../tools/stable/gen_sh.py) · [Attribution](../NOTICE)

```rust
use opstone::{sh::{Cpu, InstructionId, SuperH}, Backend, Endian};

let cpu = SuperH::new(Cpu::Sh4A, Endian::Big).with_dsp(true);
let packet = cpu.decode_one(&[0xf8, 0x00, 0x60, 0xde], 0x1000)?;
assert_eq!(packet.id, InstructionId::DSP);
assert_eq!(packet.operands.len(), 3);
assert_eq!(packet.to_string(), "psub a1,y1,a0 pmuls x0,y0,a1");
# Ok::<(), opstone::DecodeError>(())
```

The native record keeps instruction byte length, data width, addressing mode, reference register-access order and group IDs. DSP single, double and parallel packets carry typed slots with opcode, source kinds, six register fields, predicate and immediate. The C adapter preserves the reference’s zero operand-type tags for DSP slots, their active DSP union members and the instruction-level data width. The formatter preserves the reference’s DSP packet spacing and 32-bit PC-relative address arithmetic.

SH2A extended words read the second halfword in big-endian order even when the first halfword uses little endian. When DSP and FPU are both selected, the decoder applies the reference’s DSP priority. Native invalid or truncated inputs carry their failing address. Reserved extended words that would exceed the reference dispatch table or public operand array return a bounded failure in Rust. The differential covers all first halfwords and sampled defined SH2A extended operands. It excludes reserved extended combinations with undefined C behavior.

## Stable C results

Both stable APIs returned matching status, size, PC, bytes, mnemonic, operand text, all active SH operand fields, ordered read and write registers, groups, register and operand queries, and final cursor on **3,461,080 of 3,461,080 requests**. The run observed every public instruction ID from 1 to 158. The SH2A payloads and adjacent DSP transfer slots are sampled. [Differential corpus](../capstone-ffi/tools/check_sh.py) · [C probe](../capstone-ffi/tests/sh_corpus.c)

| Inputs | Bulk and iterator requests | Exact |
|---|---:|---:|
| All 65,536 halfwords in 20 CPU, endian and coprocessor configurations | 2,621,440 | 2,621,440 |
| Every DSP second-halfword selector in six DSP configurations | 786,432 | 786,432 |
| SH2A extended selectors, operand payloads and short tails | 52,040 | 52,040 |
| Cursor, skip-data, empty and truncated controls | 1,120 | 1,120 |
| Windows of both upstream C program samples | 48 | 48 |

The unmodified stable C client `test_sh.c` produced identical output. The unmodified Python client `test_sh.py` raises the same `AttributeError` with either library because it reads the instruction’s `sh_size` from an operand. Changing only those two reads to `insn.sh_size` in a temporary client produced matching output on all 175 lines. [Python comparison](../capstone-ffi/tools/check_sh_binding.py)

## Release benchmark

On macOS 27.3 arm64 the SH4A/FPU corpus contained 150 instructions in 300 bytes, one witness for each reachable public ID and rendered mnemonic in this configuration. Its SHA-256 is `8554b9f857718e44a0ea0d16acd33b0f8064f11fbbf21571b277246f9c8d9496`. Each engine processed 300,000 instructions per sample, with one warm-up and five measured samples. Native formatting consumed predecoded records. The common C iterator computes an identical checksum over full-detail results. The benchmark writes the corpus, environment and sample times to `target/stable-abi/sh/`. [Benchmark driver](../capstone-ffi/tools/benchmark_sh.py)

| API | Decode, million insn/s | Format, million insn/s | Combined, million insn/s |
|---|---:|---:|---:|
| Native Rust | 17.47 | 39.93 | 11.48 |
| Stable C API on Rust | — | — | 2.19 |
| Capstone 5.0.9 C iterator | — | — | 14.81 |

```sh
python3 -m venv target/sh-gen-env
target/sh-gen-env/bin/python -m pip install pycparser==2.23
target/sh-gen-env/bin/python tools/stable/gen_sh.py /path/to/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo test --locked --offline --test sh
cargo build --release --offline --locked --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
cargo build --release --offline --locked --example probe
python3 capstone-ffi/tools/layout.py
python3 capstone-ffi/tools/check_sh.py
python3 capstone-ffi/tools/clients.py
python3 capstone-ffi/tools/check_sh_binding.py
python3 capstone-ffi/tools/benchmark_sh.py --rounds 2000 --samples 5
```
