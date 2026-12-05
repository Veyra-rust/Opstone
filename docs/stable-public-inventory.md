# Capstone 5.0.9 public API inventory

On arm64 macOS, Opstone and the pinned full 5.0.9 build matched on **1,580,125 public C observations**. The same C client linked separately against each static library. Each row compares the returned status and observable outputs, including exact name strings, null pointers and per-handle errors.

| Operation | Compared observations |
| --- | ---: |
| Open architecture and mode | 74,145 |
| Set mode through `cs_option` | 148,284 |
| Other scalar option calls | 227,456 |
| Pointer-based skip-data and mnemonic setup | 3,554 |
| Instruction, register and group names | 898,825 |
| Version, support, errors, record queries and iterator state | 405 |
| Decode records across all accepted mode combinations | 227,456 |

For each of the 18 architectures, the client opens every subset of the 12 bits used by the release header, each remaining bit individually, and mixed invalid controls. All **1,777 accepted architecture/mode pairs** then run through option and name queries. Mode setting uses both the ordinary 32-bit value and a value with bit 32 set on 64-bit hosts. Capstone takes the option as `size_t`. With the tested Clang/GCC release builds, the unsigned mode mask tests its low 32 bits. MSVC sign-extends masks that disallow bit 31. On Win64 this rejects high-bit values for x86, M680X, MOS65XX, RISC-V and TriCore. For example, setting x86 mode to `0x100000008` returns `CS_ERR_OPTION` on Win64 and `CS_ERR_OK` on arm64 macOS. On 32-bit hosts the wider controls are omitted.

The decode comparison uses each accepted architecture/mode pair twice, first at open, then through a mode change on an existing handle. Each path processes a zero-filled input and 31 deterministic byte patterns at a wrapping address through bulk and iterator calls. The 227,456 requests included 193,922 accepted records. The checker compares the instruction ID, bytes, address, size, both text fields, groups, implicit register lists, generic writeback, error and iterator position. It reports field names and input bytes for mismatches. This exposed independent generic and architecture-specific writeback flags on ARM64 and x86's rendering when the raw mode mask is zero. Per-architecture suites check the architecture-specific operand unions. [ARM64 record fields](arm64-stable.md) · [x86 mode behavior](x86-stable.md)

The name scan covers the complete numeric instruction, register and group intervals in the shipped headers, including aliases, empty entries and reserved holes. It checks all accepted modes, all six syntax settings for ARM's register aliases, and out-of-range sentinels. TriCore's reference register-name routine addresses its table by subtracting one from the register number, with a defined domain of 1 through `TRICORE_REG_ENDING - 1`. The equality count covers that entire interval. Five separate Rust-side controls verify null results for invalid TriCore register numbers.

The state controls compare the sticky error and cursor after a failed decode and an empty input, wraparound addresses, caller-owned and library-allocated iterator buffers, and mixes of bulk and iterator calls on a Thumb handle. A nonempty failed iterator attempt stores the attempted address in the slot. The 5.0.9 bulk decoder resets the handle's Thumb IT state on entry. Its iterator continues the pending predicate at the caller's next address. The native Rust iterator has its own documented stream behavior.

After building the reference and Rust library, run the strict checker and the allocator/option controls.

```sh
python3 capstone-ffi/tools/inventory.py
python3 capstone-ffi/tools/check_runtime.py
```

The inventory writes category counts and the first 30 mismatches per category to `target/stable-abi/public-inventory/`. It exits unsuccessfully on any difference. Instruction-field coverage and performance are measured in the individual architecture reports. [Stable compatibility results](compatibility.md)

The host-client workflow builds one inventory executable per target against the release shared library. It runs that binary beside each library on Windows x64 and Linux i686. Each job uploads name, mode and option totals and any field mismatches. [Host workflow](../.github/workflows/stable-hosts.yml)
