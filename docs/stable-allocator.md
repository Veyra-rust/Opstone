# Capstone 5.0.9 allocator observations

A C program registers five application callbacks with `cs_option(0, CS_OPT_MEM, ...)`. It assigns each allocation a serial number and records malloc sizes, both calloc arguments, realloc sizes, free order and null frees. The same source runs against the original release and the Rust library. The Rust adapter retains the allocator associated with each owned block.

On arm64 macOS, **97/97 lifecycle traces** matched across all 18 architectures. The probe opens and closes handles, injects a failed handle calloc for every architecture, repeats iterator decoding, and uses the bulk entry point. It covers both detail settings, output-pointer sentinels on a failed first allocation, failed M68K/M680X/SH initializers, M680X/EVM/WASM mode rejection after allocation, and BPF retry after a failed instruction scratch allocation. Each trace checks the allocator arguments and order alongside the public API results. The Windows x64 and i686 Linux host workflow runs the same client with all 18 reference architectures enabled.

On this LP64 host, the reference allocates a 200-byte common handle and an 88-byte register descriptor for the architectures using `MCRegisterInfo`. x86 also allocates 15,289 lookup entries of two bytes and 15,289 of four bytes. On other hosts the adapter derives the handle, descriptor and decoder scratch sizes from C-layout fields and host pointer alignment. Mapping caches are allocated on first use. A failed first handle or bulk-array calloc leaves the caller's result pointer intact. A checked initializer failure frees the common handle and clears the output handle. The C client also verifies that reads of a BPF instruction can be retried after the temporary allocation fails.

The native Rust decoder uses Rust-owned instruction tables and scratch storage. The stable adapter represents the caller-observable allocator lifecycle separately. The tests exercise selected normal instructions on each architecture. Other generated alias printers can make additional temporary string allocations. Those per-instruction allocations, all ARM operand-specific cache triggers, ordering across multiple retained mnemonic overrides and replacement of the process-wide callback table while handles are live remain outside the verified lifecycle coverage. Some 5.0.9 internal paths dereference a failed allocation and have no defined recovery result. The failure-injection cases target upstream branches that check allocation failure.

```sh
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
cargo build --release --locked --offline --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_runtime.py
```

The runner writes both clients' full allocation traces to `target/stable-abi/runtime/`.


## ARM64 instruction allocations

The stable adapter allocates two copies of each selected generated alias template through the registered allocator. It keeps the second copy as the mnemonic and frees each copy after printing the same fragments as the release. The SME matrix tile printer also allocates its rewritten horizontal or vertical register name.

On arm64 macOS, 1,895,360/1,895,360 fixture and selector requests matched, including 3,393,224 allocator calls interleaved with 2,605,400 formatter calls. A second corpus of 65,536 seeded words with four option combinations matched all 262,144 requests. Both C clients check the operation, size, calloc argument order, query-local pointer identity, order relative to formatting, formatted arguments, output text, ID and instruction size. This test exercises successful allocation.

```sh
python3 capstone-ffi/tools/check_arm64_callbacks.py --allocations
python3 capstone-ffi/tools/check_arm64_callbacks.py --allocations --seed 0x71c985 --count 65536
```
