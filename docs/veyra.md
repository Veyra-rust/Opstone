# Veyra native integration

The production patch applies to Veyra `38a82e069d0944972fc50a6dfb44048b99b2a413`. It pins public Opstone `bf4396d5cbf291bc15d1a086bc84ae3538e85355` and makes Opstone the default decoder for all six modes. The optional `legacy-capstone` feature selects the older bridge for ARM32, Thumb, x86 and x86-64. The patch includes the Cargo lockfile, installation documentation, package tests and compiler-matrix regressions. [Patch tested at Opstone 8e8afaa](https://github.com/Veyra-rust/Opstone/blob/8e8afaa4fec934ba243723f6626876efe3f29efd/tools/modes/veyra/opstone-default.patch)

## Consumer compatibility

Veyra’s bridge uses Capstone 5.0.9 (`022575848782a4801fd150fdbc927effcbca0864`). It reads register names, operand access, widths, memory addressing, shift/subtraction flags, predicates, control flow and direct targets. Opstone’s native records follow Capstone 6.0.0-alpha12 (`3fac3cfada378a610c23c39cc027df449c27f5be`). The adapter maps Rust types to Veyra’s operands and flow. It uses register names and typed values so differences in numeric IDs between versions do not change the lifter inputs. The separate full-library replacement target is the 5.0.9 public C surface.

## ARM stack regression

With the adapter from Opstone `2866841ae07ed1daf75296d356306999b1951d10`, all 41 Veyra Rust tests passed. The full compiler matrix failed on ARMv7 ELF `add_three` from `tests/fixtures/portable.c`, built with `clang -target armv7-unknown-linux-gnueabihf -O0 -g -fno-stack-protector -ffreestanding`. Veyra marked both `push {r11, lr}` and `pop {r11, pc}` as modified. Push produced opaque IR. Pop had return flow and omitted both stack loads and SP restoration.

The adapter now checks for an explicit memory operand or a base register followed by a register list before mapping writeback to the generic modifier. A stack alias has only its register list. The Thumb form `adds r0, #3` has a tied destination and no explicit memory base. Both can use the normal scalar lifter. Opstone’s public A32 stack records retain writeback and SP read/write effects. A regression verifies that `str r0, [r1, #4]!` and `ldm r0!, {r2,r3}` retain their explicit-base modifier. [Public record regression](../tests/arm_stack.rs)

The compiler tests evaluate unoptimized IR with distinct stack, saved-register and link-register values. For initial SP `S`, push must store the saved register at `S-8`, then LR at `S-4`, then decrement SP by 8. Pop must load the saved register and return target in that order, restore SP and terminate the block with return flow. The matrix evaluates the original compiler fixture and checks deterministic A32, narrow Thumb and wide Thumb stack encodings. This also exercises the saved-register contract with compilers that omit the frame on a leaf function.

## Verification

On Veyra `38a82e069d0944972fc50a6dfb44048b99b2a413` with the production Opstone pin `bf4396d5cbf291bc15d1a086bc84ae3538e85355`, the macOS arm64 run passed 42 Rust tests, the full linked compiler matrix, ARM/Thumb interworking, the Mach-O suite and the local CoreVideo regression. The compiler matrix covered 16 cross-compiled objects and 96 source/IR value comparisons, including the ARM stack regression. The archived CLI passed the six-mode and plugin checks. Its executable linked only system libraries. The tested macOS package SHA-256 was `e2f27af5f080628b792ee50ec0d3a4d27683086da4bde33bc12b9d7b7eb07231`.

On Ubuntu, the production pin and the Opstone checkout at `8e8afaa` each passed the compiler and package jobs. Both jobs exercised the packaged binary on a clean host with Capstone absent. Each job retains the archive, checksum and linked-library listing. [Production pin](https://github.com/Veyra-rust/Opstone/actions/runs/47490766549/job/145582727123) · [Opstone checkout](https://github.com/Veyra-rust/Opstone/actions/runs/47490766549/job/145582726851)

At the original Veyra regression revision `8ae61009c88d12d9f318e5f8310e10ce94d1613e`, the macOS arm64 run passed 42 Rust tests, the full linked compiler matrix, ARM/Thumb interworking, the Mach-O suite and the local CoreVideo symbol/IR regression. The package smoke test unpacked the release archive, exercised all six modes and loaded the fixture plugin. Its executable linked system libraries including SQLite. The library listing and symbol table contained no Capstone library or decoder entry point. The development host had Capstone 5 installed for reference checks.

Run the following from Opstone. The driver checks and applies the production patch in an isolated checkout and retains the package and dependency listing. The local mode substitutes the current Opstone checkout. The linked matrix needs Clang, LLVM linkers and debug tools, and the usual Veyra build prerequisites. With a populated Cargo cache, add `--offline`.

```sh
python3 tools/modes/check_veyra.py --veyra /path/to/Veyra --engine pinned
python3 tools/modes/check_veyra.py --veyra /path/to/Veyra --engine local
# Optional on macOS with the local regression image
python3 tools/modes/check_veyra.py --veyra /path/to/Veyra --engine pinned --clang /usr/bin/clang --corevideo /path/to/CoreVideo
```

To reproduce the original failure, check out Veyra `8ae61009c88d12d9f318e5f8310e10ce94d1613e`, apply the integration patch from Opstone `6355cc3`, replace `src/decode/native_modes.rs` with the output of `git -C /path/to/Opstone show 2866841:tools/modes/veyra/native_modes.rs`, build and run `python3 tests/matrix.py --vra target/release/vra --require-linked`. The first failing check is the opaque A32 push.

At Opstone `70b8ba0bc021f0ae666dcd33bca99beaac9f7bf1`, Linux CI passed the linked compiler matrix and the clean-host package check. The job built the package, checked that both the Ubuntu 24.04 container’s package list and dynamic loader cache contained no Capstone, and exercised all six modes and the fixture plugin from the archive. The job artifacts include the release archive, checksum and linked-library listing. [Successful CI job and artifacts](https://github.com/Veyra-rust/Opstone/actions/runs/47476253672) · [Workflow](../.github/workflows/veyra.yml)
