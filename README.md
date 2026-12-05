# Opstone

Opstone decodes AArch64, 16-, 32- and 64-bit x86, AArch32 in ARM or Thumb state, the MOS 6502 and M680X families, EVM bytecode, WebAssembly, classic and extended BPF, RISC-V, XCore, MIPS, SPARC, TMS320C64x, TriCore, SuperH, SystemZ, PowerPC and M68K. Each backend returns owned, architecture-specific Rust records. The library builds offline from checked-in sources and tables with zero Cargo dependencies. The AArch32 backend has partial coverage. [Compatibility results by mode](docs/multimode-results.md)

[Implementation status and roadmap](Progress.md)

Add Opstone to a Rust project from GitHub.

```sh
cargo add opstone --git https://github.com/Veyra-rust/Opstone.git
```

## Using the Capstone 5 C interface

Build the static and shared libraries from an Opstone checkout. The build uses the checked-in Rust sources and tables.

```sh
cargo build --release --locked --offline --manifest-path capstone-ffi/Cargo.toml --target-dir target/capstone5
```

Use the 5.0.9 headers in `capstone-ffi/include` and link the library from `target/capstone5/release`. On Linux and macOS, applications can link the static `libcapstone.a` directly. For dynamic loading, install the shared library under the versioned filename expected by existing clients, `libcapstone.so.5` on Linux or `libcapstone.5.dylib` on macOS. The Windows shared build produces `capstone.dll`. [Public API and platform verification](docs/compatibility.md)

## Selecting a backend

| Input mode | Rust decoder |
| --- | --- |
| ARM64 or ARM64e | `AArch64::default()` for standard A64 encodings including pointer authentication. Set `apple_proprietary` for the optional Apple encodings. |
| 16-bit x86 | `X86::new(x86::Mode::X16)` |
| x86 | `X86::new(x86::Mode::X32)` |
| x86-64 | `X86::new(x86::Mode::X64)` |
| BPF | `bpf::Bpf::new(bpf::Mode::Extended, Endian::Little)` or `Mode::Classic`. Both byte orders are supported. |
| MIPS32, MIPS64 and microMIPS | `mips::Mips::new(mode, endian)` |
| SPARC or SPARC V9 | `sparc::Sparc` |
| PowerPC | `powerpc::PowerPc::new(mode, endian)`. [Profile and syntax coverage](docs/powerpc.md) |
| Motorola 68000 family | Six CPU profiles. [Coverage, extension words and timings](docs/m68k.md) |
| SystemZ | `systemz::SystemZ`. [Coverage and timings](docs/systemz.md) |
| Infineon TriCore | `tricore::TriCore(profile)` |
| TMS320C64x | `tms320c64x::Tms320C64x { endian, detail: true }` |
| SuperH | `sh::SuperH::new(sh::Cpu::Sh4A, Endian::Big)`. Select FPU or DSP decoding with `with_fpu` and `with_dsp`. [Compatibility](docs/sh.md) |
| M680X | `m680x::M680x::new(m680x::Cpu::M6809)`. Select the CPU profile for the input. |
| XCore | `xcore::XCore` |
| RV32/RV64 with optional compressed instructions | `riscv::RiscV` |
| WebAssembly (Capstone 5.0.9 instruction set) | `wasm::Wasm` |
| EVM (Capstone 5.0.9 instruction set) | `evm::Evm` |
| MOS 6502, 65C02, W65C02, 65816 | `mos65xx::Mos65xx::default()` selects the 6502. Set `cpu` to choose the processor and 65816 immediate widths. |
| ARM32 | `Arm::new(arm::Mode::Arm, Endian::Little)` |
| Thumb and Thumb-2 | `Arm::new(arm::Mode::Thumb, Endian::Little)` |

```rust
use opstone::{arm, x86, Arm, Backend, Endian, X86};

let bytes = [0x48, 0x90, 0xc3];
let x32 = X86::new(x86::Mode::X32).decode_one(&bytes, 0x1000)?;
let x64 = X86::new(x86::Mode::X64).decode_one(&bytes, 0x1000)?;
assert_eq!((x32.mnemonic(), x32.size), ("dec", 1));
assert_eq!((x64.mnemonic(), x64.size), ("nop", 2));

let thumb = Arm::new(arm::Mode::Thumb, Endian::Little);
let code = [0x0c, 0xbf, 0x01, 0x20, 0x02, 0x20];
let records = thumb.instructions(&code, 0x2000).collect::<Result<Vec<_>, _>>()?;
assert_eq!(records[1].mnemonic(), "moveq");
assert_eq!(records[2].mnemonic(), "movne");
# Ok::<(), opstone::DecodeError>(())
```

`Backend::instructions` advances by the decoded byte size and stops at the first error. Each iterator starts with fresh Thumb IT and VPT state. For manual sequential decoding, pass the same `StreamState` to `decode_next`. When entering in the middle of an IT block, restore state saved at that boundary or replay from the IT instruction. An isolated `decode_one` starts with no incoming predicate. Select `Endian::Big` for big-endian ARM or Thumb instruction bytes. Each backend provides `Display` and `write_operands` for text rendering.

For x86, `insn.display_with(x86::Syntax::Att)` renders AT&T syntax and exposes the corresponding operand order. The default is Intel syntax. The native ARM and x86 records follow the pinned Capstone 6 reference. MOS65XX uses Capstone 5.0.9 IDs and addressing modes. [x86 syntax and coverage](docs/x86-syntax.md) · [MOS65XX API and coverage](docs/mos65xx.md)

The Veyra integration patch makes all six of its target modes use Opstone by default. The clean-host package test exercises those modes with Capstone absent. The roadmap tracks residual ARM and Thumb coverage and the broader stable C compatibility work. [Veyra verification](docs/veyra.md) · [Roadmap](Progress.md)

## AArch64 API

```rust
use opstone::{AArch64, Backend};
use opstone::aarch64::{InstructionId, OperandValue, Register};

fn main() -> Result<(), opstone::DecodeError> {
    let engine = AArch64::default();
    let bytes = [0x3f, 0x00, 0x02, 0xeb]; // cmp x1, x2
    let insn = engine.decode_one(&bytes, 0x1000)?;
    assert_eq!(insn.id, InstructionId::SUBS);
    assert_eq!(insn.alias_id, Some(InstructionId::ALIAS_CMP));
    assert_eq!(insn.operands[0].value, OperandValue::Register(Register::X1));
    assert_eq!(insn.registers_written, [Register::NZCV]);
    assert_eq!(insn.to_string(), "cmp x1, x2");
    Ok(())
}
```

`engine.instructions(&bytes, address)` yields a result for each instruction. Addresses wrap at 64 bits. An empty slice ends iteration normally. A short trailing word or invalid encoding yields one error at the failing address and ends iteration. `decode_one` distinguishes truncated input, invalid encodings, and recognized instructions with unsupported lowering. It returns architecturally suspect encodings accepted by the reference with the `soft_fail` flag.

Each AArch64 record includes the encoded word, byte size, address, canonical and alias IDs, ordered operands and their access modes, register reads and writes, writeback, post-index mode, condition code and flag updates. Memory operands retain signed displacements. PC-relative operands carry target addresses as the reference's signed 64-bit immediate bit pattern. Interpret those bits as `u64` for an address. The default byte order is little endian. The options on `AArch64` select big endian, Apple proprietary encodings, real instruction operands, relative branch text and syntax variants.

Use `Display` for a complete instruction or `write_operands` to append operand text to an existing buffer. Decoding builds typed values and a display recipe for the original encoding. Rendering happens on request. The JSON-lines probe shows how to serialize the structured record and render its text independently. [Probe source](examples/probe.rs)

## Build and verify

```sh
cargo build --offline --release --locked
cargo test --offline --locked
cargo build --offline --release --example probe
tools/build-reference.sh /Volumes/owc/capstone
python3 tools/upstream-tests.py /Volumes/owc/capstone
python3 tools/differential.py --strict --real-details --alternate-options --random-count 65536
python3 tools/check_raw.py --mutate
python3 tools/check_coverage.py
python3 tools/benchmark.py --rounds 4000 --samples 5
```

The verification tools require Python with PyYAML, a C compiler, CMake and the pinned source tree. On the machine used for this run the Rust tools were available by adding `/Volumes/owc/research/V8-audit/v8/third_party/rust-toolchain/bin` to `PATH`. The Cargo build itself requires only Rust. [Verification procedure](docs/verification.md) · [Measurements and coverage](docs/results.md)

## Reference and generation

The supplied checkout's default ref was `origin/next`. It had no local or remote-tracking `main`. The reference is its clean checked-out commit **3fac3cfada378a610c23c39cc027df449c27f5be**. All generation and tests in this milestone use that pin. Source paths below are relative to the reference checkout.

| Stage | Capstone source and behavior | Rust implementation |
| --- | --- | --- |
| Framing | `cs.c` dispatches via the callbacks installed in `arch/AArch64/AArch64Module.c`. `AArch64Disassembler.c` requires four bytes and reads the word in the requested byte order. | `AArch64::decode_one` validates the slice and supplies a word to the backend. |
| Recognition | `AArch64GenDisassemblerTables.inc` supplies the primary and fallback decoder programs. Predicates and operand helpers validate fields, choose an internal opcode, and construct an `MCInst`. `AArch64GenInstrInfo.inc` supplies tied and implicit operands. | `decode.rs` walks the tables, extracts fields and constructs an opcode plus ordered register/immediate values. `decode/operands.rs` implements the custom decoders. |
| Public identity and access | `AArch64Mapping.c` and the `AArch64GenCSMappingInsn*` files map opcodes, implicit accesses and operand roles. `include/capstone/aarch64.h` defines the public IDs. | `metadata.rs` indexes deduplicated descriptions. The public record carries both canonical and alias IDs. |
| Aliases, syntax and final detail | `AArch64InstPrinter.c`, `AArch64GenAsmWriter.inc` and `AArch64GenSystemOperands.inc` choose spelling, preferred aliases and operand forms. The mapping layer completes detail while printing. `fill_insn` extracts mnemonic and operand text. `AArch64_reg_access` combines implicit and explicit accesses. | `aliases.rs` and `writer.rs` select a typed display recipe. `detail.rs` resolves memory, vector, system and alias operands and their accesses. Formatting walks the saved recipe. |

All table generators read versioned inputs from the reference Git object database. Running them in sequence reproduces the checked-in files in `src/aarch64`.

```sh
python3 tools/gen_decode.py /Volumes/owc/capstone
python3 tools/gen_writer.py /Volumes/owc/capstone
python3 tools/gen_metadata.py /Volumes/owc/capstone
```

The decoder generator extracts the two decision tables, operand programs, register classes and instruction descriptors from the generated decoder, instruction and register includes plus `AArch64Disassembler.c`. The writer generator uses the asm writer, register info and system operand includes. It evaluates TableGen's opcode switches once at generation time with symbolic operand-printer calls. The metadata generator reads the public header, instruction and operand mappings, alias maps and system operand definitions. No fixture bytes or expected disassemblies are generation inputs. Keep the third-party notices and full license texts with distributions. [Attribution and license requirements](NOTICE)

## Compatibility scope

The Rust AArch64 backend follows the full-detail decoder at the recorded development commit. Capstone's default non-Apple feature predicates accept extensions from several CPU generations. Opstone follows that behavior and separately gates the Apple encodings. Successful disassembly therefore describes the instruction encoding; CPU-specific execution support needs a separate feature check.

The Rust API uses owned values, optional fields and typed decode errors. It preserves numeric operand and instruction identifiers wherever a public ID exists. A real-operand record can include the reference's empty operand slot (`OperandValue::Invalid`), or an alias-specific register access in addition to the encoded operands. The separate C library targets Capstone 5.0.9. It implements instruction-group queries, skip-data callbacks and bulk and iterator disassembly across the release’s 18 architectures. The compatibility inventory records the measured coverage and remaining differences. [C API inventory](docs/stable-public-inventory.md) · [Architecture coverage](docs/compatibility.md)

## Backend implementation

The AArch64, AArch32 and x86 backends share the iterator, typed errors and output interfaces. Both Arm backends use the same interpreter for LLVM disassembler table bytecode. x86 selects an opcode using prefix attributes, opcode maps and ModR/M decisions, then decodes operands and applies the Intel writer recipe. The AArch32 backend decodes ARM, 16-bit Thumb and 32-bit Thumb forms and tracks IT state per stream.

Rebuild the x86 and AArch32 tables from pinned Git objects with the commands below. The generators read public headers, opcode and register mappings, disassembler tables, and assembly printer or operand descriptions. Generation uses Python 3 and a C compiler. The library uses only Rust at build and run time.

```sh
python3 tools/gen_mode_ids.py /Volumes/owc/capstone
python3 tools/gen_x86_lookup.py /Volumes/owc/capstone
python3 tools/gen_x86_operands.py /Volumes/owc/capstone
python3 tools/gen_arm_simd.py /Volumes/owc/capstone
```

## License

Original Opstone code is licensed under BSD-3-Clause. You can use, modify, and redistribute it, including in commercial projects, under the terms in [LICENSE](LICENSE).

Capstone and LLVM portions carry their respective licenses. Attribution and redistribution terms are documented in [NOTICE](NOTICE) and [licenses/](licenses/).
