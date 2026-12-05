# WebAssembly

The native backend implements all 172 opcode bytes allocated by Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. Records expose explicit instruction IDs, instruction and operand lengths, operand types and the reference's numeric, control, memory, variable or parametric group. Floating-point constants retain every payload bit. The input starts at an instruction boundary. The fixture extractor locates function bodies in a WebAssembly object and skips their local declarations before decoding.

```rust
use opstone::{wasm::{OperandValue, Wasm}, Backend};
let i = Wasm.decode_one(&[0x28, 0x02, 0xac, 0x02], 0x1000)?;
assert_eq!(i.operands[1].value, OperandValue::VarUint32(300));
assert_eq!(i.operands[1].size, 2);
assert_eq!(i.to_string(), "i32.load 0x2, 0x12c");
# Ok::<(), opstone::DecodeError>(())
```

## Compatibility boundaries

- Integer constants use the pinned unsigned LEB128 detail and text. Block types follow the reference's seven-bit convention. The memory size/grow and indirect-call lengths also follow 5.0.9, including when consuming code from current compilers. Modern WebAssembly extensions outside the pinned instruction table are unsupported.
- A branch table retains all label depths in Rust. Its C operand carries the count, a full-width virtual address for the first label, and the default label. The reference formats that address using the low 32 bits. The C iterator consumes the full instruction and truncates the public byte array at 24 bytes.
- The native Rust API requires a complete alignment and offset in every memory instruction. The stable C API reproduces the 5.0.9 partial record when the alignment is valid and the offset is missing or malformed. For bytes `28 02`, it returns `i32.load 0x2, 0x0`, consumes one byte and reports a second operand of value zero and size `UINT32_MAX`. Both APIs reject an incomplete alignment. [Native tests](../tests/wasm.rs)

## Verification and throughput

All **71,682** requests in the stable C corpus matched on the selected fields, including 41,608 decoded records and 30,074 rejections. The suite exercises all first bytes, LEB widths and overflow, floating-point bit patterns, branch tables and calls, near-wrap addresses, and both allocating and iterator APIs. It compares operand types, widths and values independently of text, along with IDs, byte records, operand queries, groups and cursor movement. The unmodified stable Python WebAssembly client produced identical output against both libraries. A further 133,120 allocator and formatter comparisons matched on 183,028 allocation events and 98,088 formatter calls, including partial memory operands.

Three wasm32 functions compiled with Homebrew Clang 21.1.7 from the shared C workload contributed 171 instruction bytes. Both libraries agreed on all 99 sequential instruction records using 5.0.9 boundaries. The concatenated byte corpus has SHA-256 `55e8504e9bfb767eeed6347299966049c97a9e6e0822d22eee52f3ab55d27b83`. [Compiler workload](../tests/reference/modes/workload.c) · [Function bytes](../tests/reference/modes/wasm.hex)

On an Apple M4 running macOS 27.3 arm64, the median rates below are in millions of instructions per second. The benchmark discards a warmup and measures five samples of 6,000 repetitions. Native Rust (rustc 1.101.0-nightly, 41b321963) uses elapsed time for three separate phases. The C11 client (Apple Clang 21.0.0) uses process CPU time for the stable iterator, with detail enabled on both engines and matching output checksums. The stable C API always produces text.

| Release build | Native decode | Format predecoded instructions | Decode and render |
| --- | ---: | ---: | ---: |
| Opstone native Rust | 50.95 | 56.55 | 25.73 |
| Opstone stable C iterator | — | — | 3.28 |
| Capstone 5.0.9 C iterator | — | — | 13.54 |

```sh
cargo test --locked --offline --test wasm
python3 tools/stable/gen_wasm.py /path/to/capstone --check
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --release --locked --offline --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_wasm.py
python3 capstone-ffi/tools/check_printers.py --arch 13 --allocations
python3 capstone-ffi/tools/binding_clients.py
cargo build --release --locked --offline --example probe
python3 capstone-ffi/tools/benchmark_wasm.py --rounds 6000 --samples 5
# Optional corpus regeneration with Clang 21.1.7
python3 tools/stable/wasm_corpus.py --cc /path/to/clang
```

The offline crate uses checked-in Rust descriptors. The generator verifies public numeric IDs and reads the allocation table, operand readers, group assignments and mnemonic strings from pinned Git objects. [Generator](../tools/stable/gen_wasm.py) · [Attribution](../NOTICE)
