# Capstone 5.0.9 allocator observations

A C program registers five application callbacks with `cs_option(0, CS_OPT_MEM, ...)`. It assigns each allocation a serial number and records malloc sizes, both calloc arguments, realloc sizes, free order and null frees. The same source runs against the original release and the Rust library. Handles opened with installed callbacks consult the process-wide table for each allocation, resize, release and formatted fragment.

On arm64 macOS, **111/111 lifecycle traces** matched across all 18 architectures. The probe opens and closes handles, injects a failed handle calloc for every architecture, repeats iterator decoding, and uses the bulk entry point. It covers both detail settings, output-pointer sentinels on a failed first allocation, failed M68K/M680X/SH initializers, M680X/EVM/WASM mode rejection after allocation, and BPF retry after a failed instruction scratch allocation. Eight additional cases reject bulk reallocations during expansion and final shrink, check detail and skipdata in combination, and verify recovery on the next decode. Each trace checks the allocator arguments and order alongside the public API results. The Windows x64 and i686 Linux host workflow runs the same client with all 18 reference architectures enabled.

On this LP64 host, the reference allocates a 200-byte common handle and an 88-byte register descriptor for the architectures using `MCRegisterInfo`. x86 also allocates 15,289 lookup entries of two bytes and 15,289 of four bytes. On other hosts the adapter derives the handle, descriptor and decoder scratch sizes from C-layout fields and host pointer alignment. Mapping caches are allocated on first use. A failed first handle or bulk-array calloc leaves the caller's result pointer intact. A checked initializer failure frees the common handle and clears the output handle. The C client also verifies that reads of a BPF instruction can be retried after the temporary allocation fails.

The native Rust decoder uses Rust-owned instruction tables and scratch storage. The stable adapter represents the caller-observable allocator lifecycle separately. The checks cover release fixtures, sampled encoding families and selected normal instructions on each architecture. The lifecycle client also inserts, renames and removes mnemonic overrides, then verifies newest-first release during close and the point at which the caller’s handle becomes zero. ARM64 and x86 cases replace the callback table while handles and instruction arrays are live. One ARM64 case replaces the table from inside the formatter. Two others add, replace and delete a mnemonic from the formatter. Both bulk and iterator results see the current spelling and release the removed override immediately. Both sets of callbacks delegate to the same C allocator, so each accepts allocations made through the other. The stable header directs applications to install memory hooks before opening handles. A handle opened with the built-in allocator still uses its original allocator if hooks are first installed later. Some 5.0.9 internal paths dereference a failed allocation and have no defined recovery result. The failure-injection cases target upstream branches that check allocation failure.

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


## ARM32, MIPS, SPARC and PowerPC

The ARM writer allocates its hint-alias mnemonic and creates a register-access cache when an operand printer first queries it. Some NEON vector lists query the cache even with detail off. Fresh handles exercise both initial allocation and later uses. MIPS and SPARC allocate their generated alias templates. MIPS also copies a handwritten alias mnemonic after formatting its first operand. PowerPC copies generated alias templates, constructs branch-alias templates from callback-supplied text and allocates numeric register spellings during operand printing.

| Architecture | Requests | Allocator calls | Formatter calls | Exact |
| --- | ---: | ---: | ---: | ---: |
| ARM32 and Thumb | 182,112 | 193,892 | 90,240 | 182,112 |
| MIPS | 1,079,704 | 1,585,198 | 1,577,992 | 1,079,704 |
| SPARC | 857,908 | 1,307,567 | 587,752 | 857,908 |
| PowerPC | 1,515,328 | 4,592,244 | 1,904,464 | 1,515,328 |

The 17-architecture corpus matched all 10,283,636 requests, including 16,437,041 allocator calls and 11,486,992 formatter calls. The separate ARM64 corpus above covers the eighteenth architecture. The initial WebAssembly sample covered complete memory operands. A subsequent run removed the input filter. All 133,120 WebAssembly requests then matched, including 183,028 allocator and 98,088 formatter calls. [Partial offsets and reproduction](wasm.md)

A separate fresh-handle ARM32 sweep matched all 598,900 stock records and allocator/formatter traces. At 60,000 seeded windows per mode it matched 2,134,828 of 2,134,900 stock records. The remaining 72 comparisons comprise 60 decode decisions and 12 instruction records across 18 distinct inputs and four option settings. Every agreeing stock record had a matching allocator and formatter trace. Both corpora include rejection behavior. The runner writes disagreements to `mismatches.jsonl`.

```sh
python3 capstone-ffi/tools/check_printers.py --allocations
python3 capstone-ffi/tools/check_arm_printers.py --allocations --require-records
python3 capstone-ffi/tools/check_arm_printers.py --allocations --require-records --random-count 60000
```
