# Stable SystemZ, TMS320C64x and PowerPC printf callbacks

A program that registers its own `cs_opt_mem.vsnprintf` can observe the original printf format, variadic arguments, call order and remaining output-buffer length. It can also replace the resulting bytes. The stable C adapter forwards these arguments using the platform C calling convention. The native Rust library keeps formatting separate from decoding.

The SystemZ corpus includes register and address printing, signed targets, table selector paths and the original 5.0.9 MC input. TMS320C64x covers issue-unit, predicate, cross-path, memory and register-pair syntax, including the post-printer that reads the caller's first-pass output. PowerPC includes branch aliases, register names and numeric syntax, the default, QPX and paired-single decoders, and changes to branch spelling that affect the public instruction ID, condition and hint. Each CPU sees 16,384 seeded random inputs in addition to its architecture-specific corpus.

| Backend | Requests | Requests with a decoded instruction | Calls to the callback | Exact requests |
| --- | ---: | ---: | ---: | ---: |
| SystemZ | 105,720 | 81,912 | 287,704 | 105,720 |
| TMS320C64x | 86,160 | 65,904 | 147,326 | 86,160 |
| PowerPC | 124,876 | 109,540 | 103,644 | 124,876 |

Each input runs with detail on and off, once with a forwarding callback and once with one that substitutes text. The C client compares the original conversion specifier, arguments rendered by the host C library, supplied capacity, final ID, mnemonic, operands, call count and remaining bytes. The PowerPC client also compares branch condition, hint and CR0 update. These runs used an arm64 macOS host and the 5.0.9 reference pinned in [the compatibility inventory](compatibility.md).

After building the stable reference and Rust library, run the corpus with the following command.

```sh
python3 capstone-ffi/tools/check_dsp_callbacks.py
```

The checker writes request totals and the first mismatches per architecture under `target/stable-abi/dsp-controls/`. The fixed-input C control also runs in the Windows x64 and Linux i686 host-client workflow.

## Motorola 68000 and TriCore

The stable API forwards 68K integer, float, register mask, register pair, bitfield and indexed-memory formatter calls. TriCore uses the promoted argument type and integer format selected by each instruction's immediate or displacement encoding. Both consume application-provided replacement text. A C client compared the opcode, size, mnemonic, operands and a hash over every call's format string, buffer capacity and rendered arguments on arm64 macOS. The corpus uses bulk and iterator calls with forwarding and substituting callbacks.

| Backend | Requests | Decoded | Calls | Exact requests |
| --- | ---: | ---: | ---: | ---: |
| M68K | 1,143,360 | 1,017,200 | 2,791,612 | 1,143,360 |
| TriCore | 801,788 | 499,240 | 462,920 | 801,788 |

```sh
python3 capstone-ffi/tools/check_printers.py --arch 8 --arch 17
```

## x86

The stable Intel, AT&T and MASM printers use the selected native assembly template to distinguish fixed text and operands from register, scale, immediate and prefix callbacks. AT&T and Intel call the hook for different fields. The C adapter preserves the C ABI integer widths, including AT&T's 32-bit unsigned-byte conversions and 64-bit branch addresses.

On arm64 macOS, **1,594,176/1,594,176 requests** matched Capstone 5.0.9 for decode status, instruction ID and size, exact text, callback count, and the format string, remaining capacity and formatted arguments of each call. The reference accepted 1,531,128 requests and invoked the callback 2,216,296 times. The corpus includes the release MC fixtures, generated opcode/ModR/M contexts, 4,096 seeded windows per CPU mode and threshold controls. It covers 16-, 32- and 64-bit decoding, all three syntaxes, detail on/off, unsigned immediates, bulk and iterator entry points, and replacement strings of different lengths. The iterator reproduces the 5.0.9 rule that adds the comparison predicate to the generic VCMP ID after formatting.

```sh
python3 capstone-ffi/tools/check_printers.py --arch 3
```
