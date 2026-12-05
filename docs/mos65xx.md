# MOS65XX

The native Rust backend supports the 6502, 65C02, W65C02 and 65816. The reference is Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. It supplies opcode allocation, instruction IDs, addressing modes and register-effect conventions.

```rust
use opstone::{Backend, mos65xx::{Cpu, Mos65xx, Operand, Syntax}};
let cpu = Mos65xx { cpu: Cpu::W65816 { long_m: true, long_x: false }, syntax: Syntax::Motorola };
let insn = cpu.decode_one(&[0xa9, 0x34, 0x12], 0x8000)?;
assert_eq!(insn.operands, [Operand::Immediate(0x1234)]);
assert_eq!(insn.to_string(), "lda #$1234");
# Ok::<(), opstone::DecodeError>(())
```

The caller supplies the 65816 accumulator and index widths at the decode address. The iterator preserves those settings across instructions. The record keeps the addressing mode, opcode, size, typed operands, groups, status-flag update and ordered register reads and writes. Relative branch targets wrap at 16 bits. Bit-branch records keep both the zero-page operand and branch target. Block moves expose their source and destination banks in printed order. The default renderer uses `0x`. Use `write_operands_with` to render with another hex syntax from the same record.

## Verification

The generator reads the four 256-entry opcode tables, instruction descriptors and public header from the pinned Git objects. It checks all opcode slots and instruction IDs. The release crate reads the checked-in Rust tables. Native regressions cover stream widths and boundaries, relative branches, bit operands, block-move effects and truncated input. [Generator](../tools/stable/gen_mos65xx.py) · [Native tests](../tests/mos65xx.rs) · [Licensing](../NOTICE)

```sh
cargo test --locked --offline --test mos65xx
python3 tools/stable/gen_mos65xx.py /path/to/capstone --check
```

The C API sweep ran the same C11 client against each static library using the unmodified 5.0.9 headers. All **106,516 requests** matched. These comprised 56,516 decoded records, 49,980 rejections, 16 successful mode/syntax setups and four expected setup errors. The sweep covered every first opcode byte, five operand patterns, lengths zero to four and addresses near 16- and 64-bit wrap. It compared ID, size, each text field, addressing mode, typed operands, groups, ordered register effects, status updates and public operand queries independently. The general register-access query returns the reference's `CS_ERR_ARCH` on MOS65XX. Register effects are present in `cs_detail`.

Capstone 5.0.9 declares `CS_MODE_MOS65XX_65816` in its header and rejects that single bit in `cs_open`. The stable ABI reproduces that error. It accepts the long-M/X flags, then `CS_OPT_MODE=0` selects short widths and retains the CPU. The Rust API selects short widths directly. [5.0.9 architecture mode mask](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/cs.c#L202)

## Stable C iterator performance

On an Apple M4 running macOS 27.3 arm64, the C iterator produced the following median throughput in millions of instructions per second. Each sample linearly decoded the 14-instruction program 30,000 times. The program includes indexed loads and stores, an immediate add, conditional control flow, stack operations and an indirect load. The benchmark discarded one warmup, measured five samples with process CPU time, and checked matching record checksums across engines. Both iterators produce text during decoding. Timings include the stable adapter and its text production. Compilers were Apple Clang 21.0.0 and rustc 1.101.0-nightly (41b321963).

| Detail setting | Capstone 5.0.9 | Opstone stable C iterator |
| --- | ---: | ---: |
| Off | 19.332 | 3.197 |
| On | 17.589 | 2.811 |

The stable adapter currently builds and translates a native structured record even with detail disabled. The measured gap makes this path a candidate for profiling. Native text rendering can be deferred by Rust callers.

```sh
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --offline --locked --release --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_mos65xx.py
for lib in reference rust/release; do
  cc -O3 -std=c11 -I target/stable-abi/upstream/include capstone-ffi/tests/mos65xx_bench.c \
    "target/stable-abi/$lib/libcapstone.a" -o target/stable-abi/mos65xx/bench
  target/stable-abi/mos65xx/bench 0
  target/stable-abi/mos65xx/bench 1
done
```

These benchmark link commands are for macOS. On Linux, append `-ldl -lm -lpthread` when linking the Rust archive.
