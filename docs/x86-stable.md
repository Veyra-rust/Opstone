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

The 5.0.9 x86 decision tables contain 14,187 nonzero internal opcode IDs. A program linked to the release decoder identified **14,182 distinct internal opcodes** in real instructions. The five remaining table entries are `DATA16_PREFIX`, `LOCK_PREFIX`, `REPNE_PREFIX`, `REP_PREFIX` and `REX64_PREFIX`. These bytes affect the following instruction. The full 5.0.9 decoder and printers can emit 1,514 of the 1,523 public IDs. Every assignable ID has a matching complete detail record. The public ID inventory below explains the other nine declarations.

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
| Prefix and x87 ID controls | 396 | 318 | 396 |
| Predicate aliases, alternate opcodes and bulk/iterator IDs | 184,344 | 184,344 | 184,344 |
| Custom mnemonic selection | 90 | 90 | 90 |
| Zero and combined x86 mode masks | 149,553 | 149,409 | 149,553 |
| **Total** | **1,550,709** | **1,282,851** | **1,550,709** |

The comparison checks every defined x86 operand field, implicit and aggregate register lists in order, groups, the reported encoding and flag fields, exact text, bytes, size and next address. The standard Apple Clang 21.0.0 and zero-initialized release builds agreed on all instruction IDs, sizes, text, boundaries and accept/reject decisions. The standard build matched **1,465,068/1,550,709** complete records. It differed in operand access on 84,516 cases, memory operand width on 286, far-call/jump encoded immediate size on 839, derived register reads on 11,723 and writes on 20,131. Field counts overlap. The unset fields can vary with compiler and query order. The native v6 Intel and AT&T regression run matched 290,608/290,608 comparisons. A separate x86 formatter and allocator callback sweep matched 1,595,040/1,595,040 queries.

The sweep added three minimized compatibility regressions. With `66 48 68 00 00 00 00` the public size is seven bytes and the encoded immediate size is two. With `26 a4` in 16-bit mode the register-access API returns ES twice. With `f2 f0 f3 66 86 00` in 64-bit mode the public mnemonic is `xrelease xchg`.

### Public ID inventory

The comparator reads internal opcode IDs from the release decision tables, includes the opcode changes in operand translation and evaluates both generated assembly writers for predicate adjustments. It compares the resulting set with public records from both engines. A missing reference ID, unexpected ID, missing exact detail witness or change in the five consumed prefix leaves fails the full run. The report files are `public-ids.json`, `public-id-witnesses.json` and `witnesses.json`. Each positive public ID has a concrete input, virtual address, mode, syntax and options.

| Public enum names | Release behavior and controls |
| --- | --- |
| DATA16, LOCK, REPNE, REP | Their only decision-table locations are the one-byte opcodes 66, f0, f2 and f3 respectively. The prefix reader consumes these before opcode lookup. A lone byte fails. Completed inputs 66 90, f0 01 08, f2 a6 and f3 a4 return NOP, ADD, CMPSB and MOVSB. |
| REX64 | Its only table location is 48. In 64-bit mode the prefix reader requires the following byte. 48 90 returns NOP. In 16- and 32-bit modes 48 decodes as DEC. |
| XACQUIRE, XRELEASE | The mapped pseudo-opcodes have no raw decode-table leaf. The translator can select them only from the consumed REPNE or REP pseudo-opcodes. The printer spells the transactional hint on the real instruction. F2 86 00 and F3 86 00 both return XCHG. |
| FCMOVNP | The sole mapping for this public ID is internal CMOVNP_Fp32 (612), which has no leaf and no translator assignment. DB D8 through DB DF select CMOVNP_F (611) and return FCMOVNU for every x87 stack-register index. |
| VPCMP | All 120 base opcode mappings call `printSSEAVXCC` in each writer. Predicate bytes 0, 1, 2, 4, 5 and 6 add the predicate plus one to the base public ID. Every other byte selects an alternate opcode mapped to VPCMPB, VPCMPD, VPCMPQ, VPCMPW or its unsigned counterpart. |

The 5.0.9 sources place prefix handling before opcode selection, map the translated opcode to its public enum, and adjust the public ID after formatting. The comparator checks the prefix locations across every context page. It evaluates the actual Intel and AT&T writer tables, including the AT&T `CALL` override. MASM uses the Intel writer. [Prefix reader and dispatch](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/arch/X86/X86DisassemblerDecoder.c#L398) · [Predicate and pseudo-opcode translation](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/arch/X86/X86Disassembler.c#L364) · [x87 instruction mappings](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/arch/X86/X86MappingInsn.inc#L3262) · [Predicate ID adjustment](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/arch/X86/X86InstPrinterCommon.c#L46) · [Public record finalization](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/cs.c#L944)

For example, `62 f3 7d 08 3f c1 06` prints `vpcmpnleb` and returns public ID 1117, named VPCMPESTRI in the release header. A mnemonic override for the intermediate VPCMP ID can change this text to `prefixnleb` while preserving ID 1117. With a final immediate byte of 03 the same encoding returns the width-specific VPCMPB ID (1111). A rename for VPCMPB applies on that path. The tests cover every predicate byte on each of the 120 base forms across both entry points and all three syntaxes. Additional controls cover the bulk API's exemption for the floating VCMP ID and its iterator adjustment.

### Zero and combined handle modes

The full library opens all eight subsets of the 16-, 32- and 64-bit flags. The lowest set bit among 16 and 32 selects the decode mode. If neither is present, decoding uses 64-bit registers. Several release printers and metadata helpers test the literal handle mode. With mode zero, `6d` formats as `insd dword ptr es:[rdi], dx`. The instruction `48 75 a2` at address `0xfffffffffffffff8` targets `0xffffff9d`. The checks include implicit string and loop registers, opaque memory widths and control/debug register widths in all five nonstandard masks. For masks 10, 12 and 14 the C printer can index past its nine-entry address-mask array for a negative absolute memory address. Opstone uses a zero mask in that case. Those combined-mask comparisons use zero address offsets where the C lookup has no defined result. [Decode-mode selection](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/arch/X86/X86Disassembler.c#L971) · [Public register and address-mask rules](https://github.com/capstone-engine/capstone/blob/022575848782a4801fd150fdbc927effcbca0864/arch/X86/X86Mapping.c#L21)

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
python3 capstone-ffi/tools/check_printers.py --arch 3 --allocations
cargo build --locked --offline --release --example modes_probe
python3 tools/modes/check_x86_syntax.py --all-uids --random-count 30000 --strict \
  --build target/reference-modes --output target/x86-native-regression
```
