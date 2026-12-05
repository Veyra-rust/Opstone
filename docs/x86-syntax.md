# Native x86 modes and assembly syntax

The native Rust backend decodes 16-, 32- and 64-bit x86. An instruction retains its canonical numeric ID, virtual address, byte size, Intel-order operands, register access and flow. Its `encoding` field includes grouped prefixes, opcode, REX, original ModR/M, SIB, displacement, byte offsets and sizes, comparison predicates and the flag-effects mask. `raw_opcode()` identifies the internal instruction in the pinned revision.

```rust
use opstone::{Backend, x86::{Mode, Syntax, X86}};

let bytes = [0x66, 0x67, 0x8b, 0x44, 0x88, 0xf0];
let insn = X86::new(Mode::X16).decode_one(&bytes, 0xfffe)?;
assert_eq!(insn.address_size, 32);
assert_eq!(insn.to_string(), "mov eax, dword ptr [eax + ecx*4 - 0x10]");
let att = insn.display_with(Syntax::Att);
assert_eq!(att.to_string(), "movl -0x10(%eax, %ecx, 4), %eax");
assert_eq!(att.operands()[0], insn.operands[1]);
# Ok::<(), opstone::DecodeError>(())
```

Use the same view to read the mnemonic, write operand text into an existing buffer, or query operands, register access and exception suppression under the selected syntax. The two reference writers have different detail conventions for some instructions. For example, the AT&T writer puts an EVEX mask after its destination and may report a different access flag for it. The generated AT&T template identifies operands individually, including far pointers, fixed registers, comparisons and immediate shift counts.

The 16-bit mode defaults to 16-bit data and address widths. Separate prefixes can select 32-bit data, 32-bit addressing, or both. The reference presents near branch targets as 32-bit virtual addresses for both non-long modes. To resume from a known instruction boundary, pass the remaining bytes and their virtual address to `instructions` or `decode_one`.

## Verification

The native reference was Capstone revision `3fac3cfada378a610c23c39cc027df449c27f5be`. All 290,608 comparisons matched, including 226,290 accepted mode/syntax records. Each row below gives the count per syntax. The same bytes and virtual addresses were checked in Intel and AT&T.

| Mode | Cases per syntax | Accepted per syntax | Intel exact | AT&T exact |
| --- | ---: | ---: | ---: | ---: |
| 16-bit | 43,905 | 34,671 | 43,905 | 43,905 |
| 32-bit | 45,176 | 36,453 | 45,176 | 45,176 |
| 64-bit | 56,223 | 42,021 | 56,223 | 56,223 |

The corpus includes applicable upstream YAML, legacy fixtures and iterator samples, Opstone's focused and compiled samples, generated opcode-map and ModR/M contexts, and 30,000 seeded windows per mode (seed `0x16a77`). The fixture pass expands sequential instructions at the reference boundaries and retains rejected tails. Operand checks cover type, value, width, access, broadcast, zero masking, and the segment, base, index, scale and displacement of memory operands. The harness independently checks status, numeric ID, size, mnemonic and operands as rendered, read/write sets, flag updates, flow, target, SAE, rounding, and encoding detail. Encoded offsets and sizes are byte counts. Flag masks follow the pinned EFLAGS/FPU conventions.

```sh
tools/modes/build-reference.sh /Volumes/owc/capstone
cargo test --locked --offline --test x86 --test x86_syntax
cargo build --locked --offline --release --example modes_probe
python3 tools/gen_x86_operands.py /Volumes/owc/capstone --check
python3 tools/modes/check_x86_syntax.py --all-uids --random-count 30000 --strict
```

The table generator reads the pinned Intel and AT&T assembly writers, mapping tables, operand recipes, and flag definitions from Git objects. A host C compiler evaluates each generated writer over symbolic operand callbacks during regeneration. The crate reads checked-in little-endian tables and executes the decoder and both writers in Rust. Each regenerated binary must compare byte-for-byte with its checked-in version.

## Comparison with Capstone 5.0.9

A separate run compared the native API directly with stable tag `5.0.9` at `022575848782a4801fd150fdbc927effcbca0864`. It matched status, size and exact text for 288,967 of 290,508 cases (99.47%). The full stable C ABI has its own versioned adapters and field comparisons. The table reports direct native Rust results. Each reference expands fixture boundaries using its own decoded instruction sizes, which accounts for differences in totals between runs.

| Mode | Cases per syntax | Intel exact | AT&T exact |
| --- | ---: | ---: | ---: |
| 16-bit | 43,892 | 43,625 | 43,625 |
| 32-bit | 45,159 | 44,958 | 44,967 |
| 64-bit | 56,203 | 55,904 | 55,888 |

The two upstream revisions differ on UD0/UD1 instruction sizes, acceptance of MOV to CS and reserved SIMD prefixes, treatment of repeat/transaction prefixes, 16-bit CBW/CWD spellings, and compressed displacement scaling for some EVEX VMOVQ forms. Machine-readable rows with the field name, input and both results are saved under the selected output directory.

```sh
sh capstone-ffi/tools/prepare-reference.sh /Volumes/owc/capstone
python3 tools/modes/check_x86_syntax.py --all-uids --random-count 30000 --stable \
  --output target/x86-syntax-stable
```
