# Capstone compatibility

Opstone has two compatibility targets. Its native Rust API follows the local development checkout, Capstone 6.0.0-alpha12 at `3fac3cfada378a610c23c39cc027df449c27f5be`. The separately built `capstone-ffi` crate targets the public header and dynamic library of Capstone 5.0.9. The local annotated tag object `841cee33c3c630cf7d321a64f47aefe7b0b8da99` points to commit `022575848782a4801fd150fdbc927effcbca0864`. Rust records keep their development IDs. C records use the numeric IDs in the 5.0.9 header.

## Verified configuration

Use Opstone `bf4396d5cbf291bc15d1a086bc84ae3538e85355` for the tested full 5.0.9 C interface. At this pin the C clients, architecture record suites, public API inventory, custom callback controls and binary-loader checks passed on their configured hosts. The original Python binding scripts had the same outputs and exit behavior with both libraries, including the SuperH example described below. The same engine is the locked dependency in the Veyra production patch. [Stable C suites](https://github.com/Veyra-rust/Opstone/actions/runs/47490718102) · [Win64 and i686 clients](https://github.com/Veyra-rust/Opstone/actions/runs/47490718129) · [Packaged Veyra](veyra.md)

The qualification covers the default full build with all 18 architectures. Some ordinary C compiler outputs contain unset x86 or BPF fields. Opstone gives those fields deterministic values. The release has undefined behavior for certain reserved SuperH words, out-of-range TriCore register-name queries and some x86 address masks formed by combining incompatible width flags. Opstone bounds those operations. Allocator tests cover the registration order prescribed by the public header and subsequent replacement of compatible hook tables. A diet build, reduced x86 tables and the Capstone 6 C ABI are outside this release target. [x86](x86-stable.md) · [BPF](bpf.md) · [SuperH](sh.md) · [Name-query bounds](stable-public-inventory.md) · [Allocator behavior](stable-allocator.md)

## Architectures and modes

The stable release has 18 architecture IDs. The mode inventory comes from `include/capstone/capstone.h` and `cs.c` in that release. Each row links to the measured coverage or identifies the implemented backend.

| Stable ID | Architecture | Stable modes | C adapter |
|---:|---|---|---|
| 0 | ARM | A32, Thumb/Thumb-2, M-class, v8, little/big endian | Implemented. All 449 assignable IDs have exact public-record witnesses. [Encoding and profile checks](arm-stable.md) |
| 1 | ARM64 | Little/big endian | Implemented. All 1,265 assignable IDs have exact witnesses. [Selectors, aliases and held-out comparisons](arm64-stable.md) |
| 2 | MIPS | 32/64, microMIPS, MIPS2/3, MIPS32R6, little/big endian | Implemented. [Coverage and caveats](mips.md) |
| 3 | x86 | 16/32/64 | Implemented. All 14,182 instruction opcodes and all 1,514 assignable public IDs have witnesses. Raw fields unset by the release vary with the reference build. [Field-level results](x86-stable.md) |
| 4 | PowerPC | 32/64, QPX, paired singles, little/big endian | Implemented. [Reachable instructions and aliases](powerpc.md) |
| 5 | SPARC | Default, big endian, V9 | Implemented. [Corpus and caveats](sparc.md) |
| 6 | SystemZ | Default, big endian | Implemented. [Coverage, aliases and timings](systemz.md) |
| 7 | XCore | Default, big endian | Implemented |
| 8 | M68K | 68000/010/020/030/040/060, big endian | Implemented. [Reachable IDs and byte witnesses](m68k.md) |
| 9 | TMS320C64x | Little/big endian | Implemented. [Corpus and detail settings](tms320c64x.md) |
| 10 | M680X | 6301, 6309, 6800/01/05/08/09, 6811, CPU12, HCS08 | Implemented. [Modes, corpus and timings](m680x.md) |
| 11 | EVM | Default | Implemented |
| 12 | MOS65XX | 6502, 65C02, W65C02, 65816 including long M/X | Implemented |
| 13 | WebAssembly | Default | Implemented. [Scope and verification](wasm.md) |
| 14 | BPF | Classic/extended, little/big endian | Implemented |
| 15 | RISC-V | RV32/64, compressed | Implemented |
| 16 | SuperH | SH1/2/2A/3/4/4A, DSP, FPU, little and big endian | Implemented. [Corpus and timings](sh.md) |
| 17 | TriCore | 1.10/1.20/1.30/1.31/1.60/1.61/1.62 | Implemented. [Coverage and fixture differences](tricore.md) |

The stable MOS mode mask rejects standalone 65816 bit 16. Opening with either long-width flag selects the CPU. Setting the mode to zero then retains the selected CPU and clears both widths. Stable EVM accepts only mode zero at open and ignores subsequent mode changes.

The development checkout adds Alpha, HPPA, LoongArch, Xtensa and ARC. It renames ARM64 and SystemZ and reorders some numeric IDs. These five additions have no stable 5.0.9 architecture ID. ARM profiles and extensions are described in [the four-mode differential results](multimode-results.md). Native AArch64 coverage, flags and benchmarking are recorded in [the AArch64 results](results.md).

## C API and options

All 1,580,125 stable public API observations matched across 1,777 accepted architecture and mode combinations. The inventory includes every declared public name, mode and syntax variants, option errors and mixed bulk/iterator Thumb state. [Full public API inventory](stable-public-inventory.md)

All 20 public `cs_*` functions are exported. The library implements version, support, open, close, errno, strerror, option, bulk disassembly, reusable iterator slots, allocation and free, name lookups, implicit register/group queries, aggregate register access, and operand count/index. The aggregate `cs_support(CS_ARCH_ALL)` query returns true. MOS65XX exposes its implicit registers in `cs_detail` and returns `CS_ERR_ARCH` for aggregate `cs_regs_access`, as the stable engine does.

| Stable option | Implemented behavior and limits |
|---|---|
| SYNTAX | Default, x86 Intel/AT&T/MASM, MOS65XX default/Motorola. ARM NOREGNAME uses r9 through r12 for the corresponding alias names. |
| DETAIL | On/off. The Rust crate emits host-C-compatible architecture unions. Field and ordering differences appear in the differential report. |
| MODE | Reconfiguration on an open supported architecture. Architecture handlers apply mode changes independently. Skip-data keeps the width selected at its first enable. |
| MEM | The registered allocator owns public handles, arrays, iterator slots and detail. Bulk arrays start with 32 records, grow with the registered realloc and shrink to the final count. Checked allocation failures release the partial result. All 18 architectures forward registered formatter calls, including native format strings, buffer capacities, promoted arguments and caller substitutions. The allocator report covers first-use caches, temporary strings and callback ordering by architecture. [Printer comparisons](formatter-callbacks.md) · [Allocator comparisons](stable-allocator.md) |
| SKIPDATA | Default stepping is one byte for x86, EVM, MOS and WebAssembly, two for Thumb, XCore and compressed RISC-V, four for ARM/ARM64 and base RISC-V, and eight for BPF. |
| SKIPDATA_SETUP | Custom name, callback and user data. Bulk callbacks receive the entire input and offset. Iterator callbacks receive the remaining input and offset zero. The caller owns the custom mnemonic buffer and may update its contents. A zero return stops decoding. A request larger than the remaining input stops decoding. Longer valid blocks advance by the full length and publish the first 24 bytes. Decoded EVM PUSH instructions publish the last 24 bytes. |
| MNEMONIC | Custom per-instruction mnemonic and reset. The registered allocator owns new name nodes. Prefix replacement retains width and condition suffixes when the resulting name fits. |
| UNSIGNED | Unsigned immediate rendering on AArch64, ARM integer immediates and x86. Option combinations remain under differential test. |
| NO_BRANCH_OFFSET | The tag declares this option and accepts it as a no-op in its ARM dispatch. |

The public allocator lifecycle probe compares allocation sizes, free order, first-use caches and defined failure paths across all 18 stable architectures. [Allocator observations and boundaries](stable-allocator.md)

The development API uses bit flags for syntax, aliases, explicit wide immediates, underlying instruction operands, compressed instruction detail and x86 operand order. Its `ONLY_OFFSET_BRANCH` and Xtensa `LITBASE` options also differ. The stable shim has its own `cs_option` dispatcher and stable constants. All 18 stable architectures now have custom formatter comparisons. A separate Capstone 6 C ABI and diet builds remain outstanding. C formatter callbacks in the separate ABI crate use Rust 1.99 or later to forward the target's native `va_list`. Rust owns internal decoder and formatter allocations.

## Host ABI verification

The Win64 MSVC runner and the 32-bit i686 GNU/Linux runner each matched 162 layout checks across 22 public C types. On each host, four unmodified C programs linked once to the 5.0.9 shared library produced identical output when the loader selected Opstone. Two additional C programs checked the public API and allocator. Each CI artifact contains executable and output SHA-256 hashes. [Win64 run](https://github.com/Veyra-rust/Opstone/actions/runs/47480298756/job/145549376423) [i686 Linux run](https://github.com/Veyra-rust/Opstone/actions/runs/47480298756/job/145549376212)

Win64 MSVC and i686 Linux both passed the host public inventory, layout, allocator and original-client comparisons at `7f1268d`. This includes Win64 mode-option cases where the released C compiler widens a signed enum. [Host jobs and reports](https://github.com/Veyra-rust/Opstone/actions/runs/47487989400)

Both host jobs subsequently passed the expanded allocator controls for growth, shrinking, rollback after a failed realloc, and custom skip-data formatting at commit `289a4e8`. [Win64 callback run](https://github.com/Veyra-rust/Opstone/actions/runs/47480786476/job/145550957436) [i686 Linux callback run](https://github.com/Veyra-rust/Opstone/actions/runs/47480786476/job/145550957213)

Both hosts passed the additional EVM and WebAssembly typed custom printer controls at commit `0590f70`. [Callback CI](https://github.com/Veyra-rust/Opstone/actions/runs/47481130436)

The same checks run with `python capstone-ffi/tools/host_clients.py --target TARGET --reference CHECKOUT` on either host. Use a checkout at the stable commit, add the target with rustup, and install Ninja and CMake. Linux also needs the 32-bit C toolchain. Windows uses an x64 MSVC developer command prompt.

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
python3 capstone-ffi/tools/differential.py --arch ARM --arch AArch64 --strict
python3 capstone-ffi/tools/differential.py --arch ARM --arch AArch64 --address 0x100000004 \
  --opposite-endian --unsigned --noregname --strict --output target/stable-abi/differential/ARM-options
# Build the zero-initialized x86 reference using the commands in docs/x86-stable.md.
python3 capstone-ffi/tools/differential.py --arch X86 --reference-library target/x86-5-zero \
  --output target/stable-abi/differential/X86-zero --strict
python3 capstone-ffi/tools/binding_clients.py
python3 capstone-ffi/tools/check_wasm.py
python3 capstone-ffi/tools/check_mos65xx.py
python3 capstone-ffi/tools/results.py
```

The client tests build unmodified stable C clients against both libraries and compare stdout and exit status. The fixture test uses the tag's Python binding with each shared library in a separate process. It compares every active row of `suite/MC/ARM`, `AArch64` and `X86` at address zero with the fixture's mode and syntax. Each row uses a fresh handle. The counts cover public fields, including register access and x86 encoding metadata, separately from text. Use `--strict` to fail on every omission or divergence. The extra ARM option run reverses A32 and ARM64 words or Thumb halfwords before comparing the records at the supplied address. The raw x86 comparison includes eight rows with values left uninitialized by the ordinary upstream build. The separate zero-initialized x86 reference gives deterministic values for those fields. [x86 compiler and field details](x86-stable.md) The reports under `target/stable-abi/{clients,differential}` include complete cases and field names.

The shipping crate depends only on the safe native Opstone crate. The license and copyright notices for the official 5.0.9 headers and mapping data accompany the shim in [the stable Capstone license](../capstone-ffi/LICENSE-Capstone.txt). Generated Rust C layouts, names and metadata are checked in. Regeneration uses `capstone-ffi/tools/generate.py` after preparing the pinned reference, with bindgen 0.73.2, libclang, a C compiler and the pinned development checkout (set `CAPSTONE` when it is outside the sibling `capstone` directory). The ARM selector generator reads the stable LLVM decoding tables, public instruction mappings, operand access metadata and printer writeback cases. The stable shim uses the selected raw opcode to supply the 5.0.9 fields. These tools and the reference C library are development dependencies.

## Measured stable compatibility

The fixture corpus contains positive examples. A structured match requires identical ordered operands, access, implicit registers, instruction ID, flags, groups and the architecture-specific fields tested. An exact row also requires both text fields.

| Fixture set | Cases | Decoded | Exact text | Exact structured | Exact rows |
|---|---:|---:|---:|---:|---:|
| AArch64 | 4,400 | 4,400 | 4,400 | 4,400 | 4,400 |
| ARM | 5,691 | 5,691 | 5,691 | 5,691 | 5,691 |
| X86 | 2,745 | 2,745 | 2,745 | 2,737 | 2,737 |
| Total | 12,836 | 12,836 | 12,836 | 12,828 | 12,828 |

| Fixture set | Mismatches by field across the corpus |
|---|---|
| X86 | operands 8, access 4 |

10,091/10,091 ARM and ARM64 option checks at address `0x100000004` with opposite-endian inputs, unsigned immediates and ARM register-number syntax matched every measured field and both text strings.

2,745/2,745 x86 fixtures against the same 5.0.9 sources compiled with Clang automatic variable initialization set to zero matched every measured field and both text strings.

The host C and Rust probes agree on 378 sizes, alignments and field offsets across 63 public types on arm64 macOS. The dynamic-loader test compiled a client against the real 5.0.9 shared library and ran that same executable with each implementation. Its output matched. The wide callback and EVM PUSH32 controls separately check the 24-byte public record and full cursor advancement.

All 55 unmodified upstream C program/configuration pairs and both Opstone C controls produced matching output and exit status on arm64 macOS. The runner enables every architecture for the original basic, iterator and detail programs. It also compiles the individual architecture examples with the pinned public headers.

Of the 24 original Python scripts, 23 completed successfully and produced identical output, including the aggregate suite, ARM64, ARM, x86 and cross-architecture examples. The remaining SuperH example raises the same exception on both libraries. Correcting that script's size-field access produced 175 matching lines. [SuperH binding reproduction](sh.md)
