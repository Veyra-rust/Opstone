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

## Released x86 opcode coverage

The 5.0.9 x86 decision tables contain 14,187 nonzero internal opcode IDs. A program linked to the release decoder identified **14,182 distinct internal opcodes** in real instructions. The five remaining table entries are `DATA16_PREFIX`, `LOCK_PREFIX`, `REPNE_PREFIX`, `REP_PREFIX` and `REX64_PREFIX`. These bytes affect the following instruction. The public records included 1,514 of the release's 1,523 nonzero instruction IDs. The nine enum names unobserved in this corpus were FCMOVNP, DATA16, LOCK, REPNE, REP, REX64, VPCMP, XACQUIRE and XRELEASE.

The decoder reported 8,693 distinct positive opcode IDs in 16-bit mode, 9,215 in 32-bit mode and 14,037 in 64-bit mode. Each of those 31,945 mode/ID pairs was tested in Intel, AT&T and MASM syntax with both unsigned-immediate settings. Separate samples vary register and memory operands, all 256 ModR/M bytes, SIB, prefixes, truncation, detail and disassembly API. Test addresses include zero, 0x1000, 0x1fffe and eight bytes before the 64-bit address wraps.

| Corpus | Comparisons | Accepted | Exact with zero initialization |
| --- | ---: | ---: | ---: |
| Positive mode/ID, syntax and unsigned settings | 191,670 | 191,670 | 191,670 |
| Operand substitutions in positive instructions | 186,436 | 184,154 | 186,436 |
| Truncated positive instructions | 2,492 | 0 | 2,492 |
| Address and ModR/M variants | 37,632 | 32,560 | 37,632 |
| Prefix combinations | 11,664 | 10,058 | 11,664 |
| Independent inputs, seed `0x583836535441424c` | 131,072 | 88,144 | 131,072 |
| Independent inputs, seed `0x585f484f4c444f55` | 393,216 | 265,244 | 393,216 |
| Independent inputs, seed `0x5838365f4e4557` | 262,144 | 176,860 | 262,144 |
| **Total** | **1,216,326** | **948,690** | **1,216,326** |

The comparison checks every defined x86 operand field, implicit and aggregate register lists in order, groups, the reported encoding and flag fields, exact text, bytes, size and next address. The ordinary Apple Clang 21.0.0 release build matched **1,154,047/1,216,326** complete records. Both builds agreed on all 948,690 accepted instructions, IDs, sizes, text and boundaries. The ordinary release differed in 61,439 operand access comparisons, 41 BNDMK operand widths and 799 far-call/jump encoded immediate sizes. Aggregate reads differed in 8,462 and writes in 10,933 comparisons as a consequence of the release's unset operand access bytes. Counts overlap by field. Zero initialization removes all these discrepancies. The native v6 Intel and AT&T regression run matched 290,608/290,608 comparisons.

The sweep added three minimized compatibility regressions. With `66 48 68 00 00 00 00` the public size is seven bytes and the encoded immediate size is two. With `26 a4` in 16-bit mode the register-access API returns ES twice. With `f2 f0 f3 66 86 00` in 64-bit mode the public mnemonic is `xrelease xchg`.

The broad comparison links static archives into two separate test executables. Start with the reference and Rust release build commands above, then run the following from the repository root. The ordinary release comparison exits with status 1 when its field mismatches are present. Its `mismatches.jsonl` contains the complete pair of records and field labels for each such case.

```sh
cmake -S target/stable-abi/upstream -B target/x86-record-zero \
  -DCMAKE_C_COMPILER=clang -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_C_FLAGS=-ftrivial-auto-var-init=zero -DBUILD_SHARED_LIBS=OFF \
  -DCAPSTONE_ARCHITECTURE_DEFAULT=OFF -DCAPSTONE_X86_SUPPORT=ON \
  -DCAPSTONE_BUILD_TESTS=OFF -DCAPSTONE_BUILD_CSTOOL=OFF
cmake --build target/x86-record-zero --parallel
for ref in target/x86-record-zero target/stable-abi/reference
do
  report="target/x86-records-$(basename "$ref")"
  python3 capstone-ffi/tools/check_x86_records.py --reference "$ref" --output "$report/main"
  python3 capstone-ffi/tools/check_x86_records.py --reference "$ref" --random-only \
    --seed 0x585f484f4c444f55 --count 393216 --output "$report/hold"
  python3 capstone-ffi/tools/check_x86_records.py --reference "$ref" --random-only \
    --seed 0x5838365f4e4557 --count 262144 --output "$report/fresh"
done
cargo test --locked --offline --manifest-path capstone-ffi/Cargo.toml x86_stable::tests
cargo build --locked --offline --release --example modes_probe
python3 tools/modes/check_x86_syntax.py --all-uids --random-count 30000 --strict \
  --build target/reference-modes --output target/x86-native-regression
```
