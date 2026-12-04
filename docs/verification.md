# AArch64 verification

Run these commands from the crate root with Rust, a C11 compiler, CMake, Git, Python 3.10+ and PyYAML 6 available. The normal Cargo build and unit tests only need Rust. The scripts use the clean checkout at `/Volumes/owc/capstone` by default. Pass a different checkout path to the build script and Python verification commands if needed.

```sh
cargo test --offline
cargo build --release --example probe --offline
tools/build-reference.sh /Volumes/owc/capstone
python3 tools/upstream-tests.py /Volumes/owc/capstone
python3 tools/differential.py --reference /Volumes/owc/capstone --strict \
  --real-details --alternate-options --random-count 65536
python3 tools/check_raw.py --mutate
python3 tools/check_coverage.py
python3 tools/benchmark.py --rounds 4000 --samples 5
```

The shell script checks the commit and tracked files, then builds Capstone with only AArch64 enabled in an out-of-tree release directory. The C probe links the resulting static archive. The upstream Python test runner loads the dynamic library from the same build. The Rust probe uses the public crate API. The library, normal build and Rust benchmark have no dependency on either C library.

## What is compared

The reference baseline runs Capstone's own Python expected-result checks on every AArch64 test case under `tests/`, including mixed-architecture files. The differential tool uses actual results from the compiled reference with detail on. It exercises every fixed-size instruction in the YAML input buffers at the specified address and option settings. The upstream `test_iter.c` byte stream runs at 0x1000 through both engines’ iterators and single-instruction APIs. The suite also exercises `suite/MC/AArch64/*.cs`, focused cases and a reproducible sample of uniformly distributed 32-bit words. The real-detail pass selects canonical detail on the active YAML fixtures. The alternate-options pass relocates those same words to 0x10001ff8, preserves Apple feature selection, and enables big endian, register aliases, explicit wide immediates and unsigned immediate syntax. The reports separate upstream-skipped cases. Four legacy entries that exceed 32 bits are listed individually. Short legacy relocation fragments exercise the truncated-input path.

The raw mutation check compares the internal opcode, illegal flag and entire MC operand sequence. The public coverage check runs fixture words, single-bit mutations, sampled words and alternate modes for the first witness of every reachable opcode. Its report groups diagnostic examples by feature family in `target/coverage.json`.

A full match requires equal decode status. For instructions both engines decode, it also requires identical canonical ID, alias ID, size, illegal/soft-fail flag, ordered operand count/types/values/access/modifiers, register read/write lists (including enumeration order), condition, flag updates, writeback, post-index flag, mnemonic and operand string. Text comparisons between engines are byte-exact. A separate YAML check allows case, whitespace, radix and 64-bit two's-complement equivalence in expected assembly. A mismatch in operand count is recorded separately from fields of operands present on both sides.

`target/differential/summary.json` contains counts by field and fixture group. `mismatches.jsonl` includes the input, its source location, both records and all differing fields. Duplicate fixture rows count individually. Unique results use one vote per address/flags/byte string. Use `--strict` for a nonzero exit on any mismatch. `--inventory-only` exercises just the reference and reports the input count.

Both probes accept one instruction request per line. This input exercises register-pair pre-index addressing on both engines.

```sh
printf '1000 0 fd7bbfa9\n' | target/reference/reference
printf '1000 0 fd7bbfa9\n' | target/release/examples/probe
```

The columns are a hex virtual address, decimal option bits and bytes in memory order (`-` for empty input). Option bits from low to high select big endian, Apple proprietary instructions, offset-only branches, real instruction operands, Capstone register aliases, explicit wide immediates and unsigned immediates. The C probe's `raw` mode exposes the internal opcode and register/immediate sequence immediately after decoding.

## Benchmark

The fixed corpus in `tests/reference/workload.hex` is the entire 316-byte text section of four optimized functions in `tests/reference/workload.c`. It covers a scalar word hash, binary search, vectorized floating-point scaling with a scalar tail, and a callback loop with spills, indirect calls and returns. The 79 instructions run in source order from virtual address 0x1000. This measures disassembly of the code section, with each static instruction weighted equally. It characterizes throughput on general compiled code.

Apple Clang 21.0.0 and LLVM objcopy reproduced the corpus with these commands.

```sh
clang --target=aarch64-none-elf -O3 -march=armv8-a -ffreestanding \
  -c tests/reference/workload.c -o target/reference/workload.o
llvm-objcopy -O binary --only-section=.text target/reference/workload.o target/reference/workload.bin
shasum -a 256 target/reference/workload.bin
```

The benchmark driver reconstructs the bytes from the checked-in hex file. Its SHA-256 is `0f9e2e0de85a37276091a89c97f3991728a0b02452b4cda0a2ce312e7610d615`. Each engine must process every word. The driver alternates execution order and reports the median instructions per second across five samples of 316,000 instructions per engine. Timers exclude corpus I/O, snapshot preparation and console output. Each timed result contributes to a consumed checksum.

Both engines enable full detail. Capstone populates operand detail, derives several metadata fields and resolves aliases inside its printer. Its decode phase times `MCInst_Init`, backend decode and initial ID/implicit-register mapping. Its format phase runs the printer on pristine copies of decoded records, extracts strings and calls `cs_regs_access`. Its end-to-end phase uses `cs_disasm_iter` and `cs_regs_access`. Opstone's decode phase includes complete structured detail and register access. Its format phase renders previously decoded instructions to a reusable string. The end-to-end measurement includes both. Because the two engines do different work inside each phase, use the independently timed end-to-end rate for a full-pipeline comparison.
