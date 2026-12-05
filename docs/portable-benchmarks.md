# BPF, RISC-V and EVM release throughput

The two C columns time the same client calling `cs_disasm_iter` with detail enabled. Capstone 5.0.9 fills both text fields during this call. The native Rust columns measure decoding a typed record, formatting an already-decoded record into a reused string, and decoding and formatting in one loop. All rates are millions of instructions per second.

| Stream | Bytes | Instructions | Native decode | Native format | Native combined | Opstone C iterator | Capstone C iterator |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Extended BPF v1 | 568 | 70 | 48.09 | 37.21 | 21.80 | 3.79 | 5.41 |
| Classic BPF | 400 | 50 | 49.97 | 37.94 | 21.69 | 3.57 | 6.47 |
| RV32 with compressed instructions | 132 | 54 | 12.10 | 37.52 | 9.42 | 2.88 | 7.47 |
| RV64 with compressed instructions | 148 | 60 | 13.60 | 37.02 | 10.04 | 2.95 | 8.65 |
| EVM | 663 | 135 | 131.20 | 20.80 | 18.73 | 3.50 | 7.20 |

The reference was Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. The Opstone runtime was `7f1268ddf83534992065386f3b89b701eec782c8` with the benchmark modes added in this report. The host was a shared Apple M4 running macOS 27.3 (26C5056a), rustc 1.101.0-nightly (41b321963), and Apple Clang 21.0.0 for the iterator clients. Each sample iterated the corpus 4,000 times from PC 0x1000. The table uses the median of five samples after one warmup. The native probe uses elapsed time and the C clients use process CPU time. Both C libraries produced the same per-stream checksum and all three paths consumed every instruction. The small hot streams measure steady-state throughput.

## Inputs and reproduction

The compiler streams contain a checksum loop, binary search and indirect calls from the same C file. The checked-in hex files retain the object's relocatable text. The classic BPF stream uses the pinned release's `suite/MC/BPF/classic-all.cs`. The EVM stream includes each of the 135 accepted opcodes once with increasing immediate bytes. The driver accounts for the full encoded length of long PUSH instructions when checking the cursor. [Compiler source and byte streams](../tests/reference/modes/) · [Benchmark driver](../capstone-ffi/tools/benchmark_portable.py)

Run from the Opstone root. The reference checkout must contain the 5.0.9 tag. The report for each mode under `target/stable-abi/<mode>/benchmark.json` includes the input SHA-256 and individual timings.

```sh
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --release --locked --offline --example probe
cargo build --release --locked --offline --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/benchmark_portable.py --rounds 4000 --samples 5
```

The three compiled streams can be regenerated with LLVM 21.1.7 by placing its `clang` and `llvm-objcopy` on PATH.

```sh
source_file=tests/reference/modes/workload.c
mkdir -p target/portable-corpus
clang -target bpfel -mcpu=v1 -ffreestanding -O2 -c "$source_file" -o target/portable-corpus/bpfel.o
clang -target riscv32-unknown-elf -ffreestanding -O2 -c "$source_file" -o target/portable-corpus/rv32c.o
clang -target riscv64-unknown-elf -ffreestanding -O2 -c "$source_file" -o target/portable-corpus/rv64c.o
for mode in bpfel rv32c rv64c; do
    llvm-objcopy --dump-section ".text=target/portable-corpus/$mode.bin" "target/portable-corpus/$mode.o"
    xxd -p -c 32 "target/portable-corpus/$mode.bin" > "tests/reference/modes/$mode.hex"
done
```
