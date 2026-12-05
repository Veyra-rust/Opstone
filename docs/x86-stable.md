# x86 in the Capstone 5.0.9 C library

The C adapter uses the pinned 5.0.9 prefix, opcode-selection and operand rules with the native Rust table interpreter. The runtime has no dependency on the reference library. The stable Cargo feature selects the version-specific decode entry point for the C crate. Ordinary Rust callers use the native API described in [x86-syntax.md](x86-syntax.md).

Capstone 5.0.9 decodes UD0 and UD1 as two bytes, accepts MOV to CS, and uses its own rules for repeat/transactional prefixes, legacy segment overrides and mixed mandatory prefixes. It also uses a different disp8 multiplier for one EVEX VMOVQ form. The C adapter applies the released mapping for flag effects, operand access, implicit register lists and AT&T operand order/width. Far branches expose the offset and selector as separate operands. The stable flag generator reads the released source directly from Git commit `022575848782a4801fd150fdbc927effcbca0864`.

## Measured compatibility

The corpus contained 60,413 distinct mode/address/input combinations. Each ran in Intel and AT&T syntax through the public C API. It includes the upstream x86 MC files, native fixture inputs, specific version-dependent cases, generated opcode and ModR/M contexts and 2,000 random windows per mode, seeded with `0x509`. All 120,826 comparisons had matching status, ID, size, exact text, prefixes, opcodes, grouped registers, flags and addressing. Both engines accepted 113,166 records.

| Mode | Cases per syntax | Accepted per syntax | Standard C release, Intel exact | Standard C release, AT&T exact | Zero-initialized C, each syntax exact |
| --- | ---: | ---: | ---: | ---: | ---: |
| 16-bit | 15,744 | 14,428 | 15,259 | 12,212 | 15,744 |
| 32-bit | 16,836 | 15,809 | 16,350 | 13,279 | 16,836 |
| 64-bit | 27,833 | 26,346 | 27,183 | 21,209 | 27,833 |

The standard 5.0.9 release built with Apple Clang 21 matched **105,492/120,826 complete records**. Its remaining field discrepancies were operand arrays in 15,262 rows, aggregate register access in 4,830 and encoded immediate size in 72. A row can differ in several fields. The subset of distinct official 5.0.9 x86 MC entries matched 5,257/5,268 complete records across Intel and AT&T.

The original 5.0.9 printers read uninitialized local storage on several paths. In particular, `X86ATTInstPrinter.c::get_op_access` can fill fewer elements than callers later read for an EVEX mask or other extra operand. The Intel helper writes an additional terminator, but its callers can also read beyond it. The 5.0.9 far-call/jump printer copies an unset encoded immediate size. Some BNDMK memory widths likewise depend on uninitialized state. Even the reported read/write sets may vary, since the library computes these sets from the operand access byte. Opstone uses zero for these unset fields.

Rebuilding the same reference sources with Clang's `-ftrivial-auto-var-init=zero` produced **120,826/120,826 exact complete records**. This comparison uses the same public Python bindings and C API and compares every recorded field with no normalization or exclusions. A separate unsigned-immediate run matched 136/136 focused cases. The native v6 regression pass remained **290,608/290,608 exact** for the commit listed in [x86-syntax.md](x86-syntax.md).

## Reproduce

Run from the Opstone root with CMake, Clang, Python, PyYAML and the documented Rust toolchain. The temporary comparison libraries have separate directories. The scripts read tables or fixtures from the two pinned sources. Each report writes a summary and individual field mismatches to its output directory.

```sh
sh capstone-ffi/tools/prepare-reference.sh /Volumes/owc/capstone
cargo build --locked --offline --release --manifest-path capstone-ffi/Cargo.toml \
  --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/gen_x86_stable.py --check

python3 capstone-ffi/tools/check_x86.py --all-contexts --random-count 2000 \
  --output target/x86-5-release
python3 capstone-ffi/tools/check_x86.py --legacy-only --output target/x86-5-legacy

cmake -S target/stable-abi/upstream -B target/x86-5-zero -DCMAKE_BUILD_TYPE=Release \
  -DBUILD_SHARED_LIBS=ON -DCAPSTONE_ARCHITECTURE_DEFAULT=OFF \
  -DCAPSTONE_X86_SUPPORT=ON -DCAPSTONE_BUILD_TESTS=OFF -DCAPSTONE_BUILD_CSTOOL=OFF \
  -DCMAKE_C_COMPILER=clang -DCMAKE_C_FLAGS=-ftrivial-auto-var-init=zero
cmake --build target/x86-5-zero --parallel
python3 capstone-ffi/tools/check_x86.py --all-contexts --random-count 2000 --strict \
  --reference target/x86-5-zero --output target/x86-5-zero-results
python3 capstone-ffi/tools/check_x86.py --focused-only --unsigned --strict \
  --reference target/x86-5-zero --output target/x86-5-options
```
