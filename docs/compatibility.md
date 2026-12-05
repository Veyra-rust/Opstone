# Capstone compatibility

Opstone has two compatibility targets. Its native Rust API follows the local development checkout, Capstone 6.0.0-alpha12 at `3fac3cfada378a610c23c39cc027df449c27f5be`. The separately built `capstone-ffi` crate targets the public header and dynamic library of Capstone 5.0.9. The local annotated tag object `841cee33c3c630cf7d321a64f47aefe7b0b8da99` points to commit `022575848782a4801fd150fdbc927effcbca0864`. Rust records keep their development IDs. C records use the numeric IDs in the 5.0.9 header.

## Architectures and modes

The stable release has 18 architecture IDs. The mode inventory comes from `include/capstone/capstone.h` and `cs.c` in that release. Partial implementations return disassembly records and have field-level differences. A missing backend returns `CS_ERR_ARCH`.

| Stable ID | Architecture | Stable modes | C adapter |
|---:|---|---|---|
| 0 | ARM | A32, Thumb/Thumb-2, M-class, v8, little/big endian | Partial |
| 1 | ARM64 | Little/big endian | Partial |
| 2 | MIPS | 32/64, microMIPS, MIPS2/3, MIPS32R6, little/big endian | Missing |
| 3 | x86 | 16/32/64 | Partial |
| 4 | PowerPC | 32/64, QPX, paired singles, little/big endian | Missing |
| 5 | SPARC | Default, big endian, V9 | Missing |
| 6 | SystemZ | Default, big endian | Missing |
| 7 | XCore | Default, big endian | Missing |
| 8 | M68K | 68000/010/020/030/040/060, big endian | Missing |
| 9 | TMS320C64x | Little/big endian | Missing |
| 10 | M680X | 6301, 6309, 6800/01/05/08/09, 6811, CPU12, HCS08 | Missing |
| 11 | EVM | Default | Implemented |
| 12 | MOS65XX | 6502, 65C02, W65C02, 65816 including long M/X | Implemented |
| 13 | WebAssembly | Default | Implemented. [Scope and verification](wasm.md) |
| 14 | BPF | Classic/extended, little/big endian | Implemented |
| 15 | RISC-V | RV32/64, compressed | Missing |
| 16 | SuperH | SH2/2A/3/4/4A, DSP, FPU, big endian | Missing |
| 17 | TriCore | 1.10/1.20/1.30/1.31/1.60/1.61/1.62 | Missing |

The stable MOS mode mask rejects standalone 65816 bit 16. Opening with either long-width flag selects the CPU. Setting the mode to zero then retains the selected CPU and clears both widths. Stable EVM accepts only mode zero at open and ignores subsequent mode changes.

The development checkout adds Alpha, HPPA, LoongArch, Xtensa and ARC. It renames ARM64 and SystemZ and reorders some numeric IDs. These five additions have no stable 5.0.9 architecture ID. ARM profiles and extensions are described in [the four-mode differential results](multimode-results.md). Native AArch64 coverage, flags and benchmarking are recorded in [the AArch64 results](results.md).

## C API and options

All 20 public `cs_*` functions are exported. The library implements version, support, open, close, errno, strerror, option, bulk disassembly, reusable iterator slots, allocation and free, name lookups, implicit register/group queries, aggregate register access, and operand count/index. An incomplete architecture set makes `cs_support(CS_ARCH_ALL)` false. MOS65XX exposes its implicit registers in `cs_detail` and returns `CS_ERR_ARCH` for aggregate `cs_regs_access`, as the stable engine does.

| Stable option | Implemented behavior and limits |
|---|---|
| SYNTAX | Default, x86 Intel/AT&T/MASM, MOS65XX default/Motorola. ARM NOREGNAME uses r9 through r12 for the corresponding alias names. |
| DETAIL | On/off. The Rust crate emits host-C-compatible architecture unions. Field and ordering differences appear in the differential report. |
| MODE | Reconfiguration on an open supported architecture. Changing the mode resets stream state. |
| MEM | Custom process-wide C allocators are missing. Rust owns decoded arrays and iterator slots, released with `cs_free`. |
| SKIPDATA | Default stepping is one byte for x86, EVM and MOS, two for Thumb and four for ARM/ARM64. |
| SKIPDATA_SETUP | Custom name, callback and user data. Bulk callbacks receive the entire input and offset. Iterator callbacks receive the remaining input and offset zero. A zero return stops decoding. A request larger than the remaining input stops decoding. Longer valid blocks advance by the full length and publish the first 24 bytes. Decoded EVM PUSH instructions publish the last 24 bytes. |
| MNEMONIC | Custom per-instruction mnemonic and reset. |
| UNSIGNED | Unsigned immediate rendering on AArch64, ARM integer immediates and x86. Option combinations remain under differential test. |
| NO_BRANCH_OFFSET | The tag declares this option and accepts it as a no-op in its ARM dispatch. |

The development API uses bit flags for syntax, aliases, explicit wide immediates, underlying instruction operands, compressed instruction detail and x86 operand order. Its `ONLY_OFFSET_BRANCH` and Xtensa `LITBASE` options also differ. The stable shim has its own `cs_option` dispatcher and stable constants. A separate Capstone 6 C ABI, custom allocator compatibility, Windows loader/CRT validation, 32-bit host layout validation and diet builds remain outstanding.

## Verification

Run from the project root with `CAPSTONE` pointing to the original local Git checkout. The reference build uses `git archive` into the ignored target directory.

```sh
capstone-ffi/tools/prepare-reference.sh "$CAPSTONE"
export CARGO_TARGET_DIR="$PWD/target/stable-abi/rust"
cargo build --manifest-path capstone-ffi/Cargo.toml --release --offline
python3 capstone-ffi/tools/layout.py
python3 capstone-ffi/tools/inventory.py
python3 capstone-ffi/tools/loader.py
python3 capstone-ffi/tools/clients.py
python3 capstone-ffi/tools/differential.py
python3 capstone-ffi/tools/binding_clients.py
python3 capstone-ffi/tools/check_wasm.py
python3 capstone-ffi/tools/check_mos65xx.py
python3 capstone-ffi/tools/results.py
```

The client tests build unmodified stable C clients against both libraries and compare stdout and exit status. The fixture test uses the tag's Python binding with each shared library in a separate process. It compares every active row of `suite/MC/ARM`, `AArch64` and `X86` at address zero with the fixture's mode and syntax. Each row uses a fresh handle. The counts cover public fields, including register access and x86 encoding metadata, separately from text. Either comparison accepts `--strict` to fail on every omission or divergence. The reports under `target/stable-abi/{clients,differential}` include complete cases and field names.

The shipping crate depends only on the safe native Opstone crate. The license and copyright notices for the official 5.0.9 headers and mapping data accompany the shim in [the stable Capstone license](../capstone-ffi/LICENSE-Capstone.txt). Generated Rust C layouts, names and metadata are checked in. Regeneration uses `capstone-ffi/tools/generate.py` after preparing the pinned reference, with bindgen 0.73.2, libclang, a C compiler and the pinned development checkout (set `CAPSTONE` when it is outside the sibling `capstone` directory). These tools and the reference C library are development dependencies.

## Measured stable compatibility

The fixture corpus contains positive examples. A structured match requires identical ordered operands, access, implicit registers, instruction ID, flags, groups and the architecture-specific fields tested. An exact row also requires both text fields.

| Fixture set | Cases | Decoded | Exact text | Exact structured | Exact rows |
|---|---:|---:|---:|---:|---:|
| AArch64 | 4,400 | 4,399 | 4,349 | 3,959 | 3,915 |
| ARM | 5,691 | 5,569 | 5,477 | 3,354 | 3,320 |
| X86 | 2,745 | 2,745 | 2,745 | 2,736 | 2,736 |
| Total | 12,836 | 12,713 | 12,571 | 10,049 | 9,971 |

| Fixture set | Mismatches by field across the corpus |
|---|---|
| AArch64 | operands 403, access 92, flags 50, text 50, id 23, status 1 |
| ARM | operands 1,223, groups 968, access 943, flags 624, read 271, status 122, text 92, id 82, write 44 |
| X86 | operands 8, access 4, encoding 1 |

The host C and Rust probes agree on 134 sizes, alignments and field offsets across 16 public types on arm64 macOS. The dynamic-loader test compiled a client against the real 5.0.9 shared library and ran that same executable with each implementation. Its output matched. The wide callback and EVM PUSH32 controls separately check the 24-byte public record and full cursor advancement.

15/17 unmodified upstream C program/configuration pairs produced byte-identical output and exit status. The additional C controls passed.

- Exact program/configuration pairs include `mnemonic`, `arm64-basic`, `arm-basic`, `arm64-iter`, `arm64-detail`, `skipdata`, `x86-basic`, `x86-iter`, `x86-detail`, `evm-basic`, `evm-iter`, `evm-detail`, `mos-basic`, `mos-iter`, `mos-detail`.
- Divergent program/configuration pairs include `arm-iter`, `arm-detail`.
