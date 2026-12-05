# A32 and Thumb fixture comparison

Opstone decoded every valid A32 and Thumb instruction in the legacy and YAML suites at Capstone revision `3fac3cfada378a610c23c39cc027df449c27f5be`. All 19,369 formatted instructions matched. All Thumb records matched the structured comparison. Six A32 records had a register-access difference on direct BLX, for which Opstone retains an SP read and LR write.

| Input | Valid reference records | Native decodes | Exact text | Exact structured fields |
|---|---:|---:|---:|---:|
| Legacy A32 | 3,723 | 3,723 | 3,723 | 3,720 |
| YAML A32 | 3,838 | 3,838 | 3,838 | 3,835 |
| Legacy Thumb | 5,861 | 5,861 | 5,861 | 5,861 |
| YAML Thumb | 5,947 | 5,947 | 5,947 | 5,947 |

The one truncated Thumb YAML buffer also matched. All 87 compiler-generated A32 and Thumb records, all 19 upstream iterator records and their combined streams matched. The data includes scalar predicates, access on individual operands, register sets, vector lanes, memory writeback, branch behavior and canonical instruction IDs. [Comparison fields and fixture selection](multimode-results.md)

## Register lists and scalar extensions

- VFP multiple transfers preserve single-register and double-register list counts and the clamping rules the reference uses for unpredictable encodings. Vector push/pop aliases retain their VLDM/VSTM identities and implicit SP access. The security-context clear instructions expose APSR and VPR as explicit registers where encoded.
- Advanced SIMD table lookups expose the source register list. The pinned two-register lookup rejects a list starting at D31. The three- and four-register printers use successive public register IDs beyond D31. Indexed half-precision fused multiply and maximum-width widening shifts expose their source lane or shift as a typed operand.
- A32 doubleword loads and stores can start on an odd register, including SP. The paired exclusive instructions use the even/odd pair indexed by the encoding. Thumb exclusive transfers encode both registers separately. The pinned A32 STREX variants expose read/write memory access, and Thumb STREX exposes write access.
- Scalar Thumb conditional selects retain the encoded condition. A printed alias such as `cinc` spells the complementary condition. M-profile long shifts retain the paired read/write registers, the expanded shift count and the encoded saturation width where applicable. The T32 exception-return alias `eret` retains its canonical SUBS identity.

The register-list sweep matched **3,923/3,923**, including **619** invalid encodings. The synchronization, long-shift and conditional-select sweep matched **9,072/9,072**, including **2,114** invalid encodings. Both scripts compare independently generated words against the pinned C library and report differences by field. The prior arithmetic sweep continued to match **13,648/13,648** and the predicate and transfer sweep matched **34,036/34,036**. [Arithmetic and status-register tests](arm-arithmetic.md)

```sh
tools/modes/build-reference.sh /Volumes/owc/capstone
cargo build --release --locked --offline --example modes_probe
cargo test --locked --offline --test arm_extensions --test arm_register_lists --test arm_arithmetic --test thumb_mve
python3 tools/modes/differential.py --output target/arm-fixture-check
python3 tools/modes/check_arm_lists.py --strict
python3 tools/modes/check_arm_extensions.py --strict
python3 tools/modes/check_thumb_mve.py --general target/arm-fixture-check
```

The comparison outputs include `cases.jsonl`, `mismatches.jsonl` and `summary.json` in the selected output directory. Regenerate the pinned Arm operand and dispatch tables with `python3 tools/gen_arm_simd.py /Volumes/owc/capstone`. Repeating the generator yielded identical files. [Attribution and licenses](../NOTICE)

## Held-out and noncanonical encodings

Two deterministic samples at PC 0x1000 or later exercised separate A32 and Thumb address spaces. Every accepted word decoded to the same public ID, size, operands and text. Every rejected word produced `DecodeError::Invalid`. The only structured differences were the existing A32 direct BLX register-access policy described above.

| Seed and selection | Windows | Accepted | Rejected | Exact including register access |
|---|---:|---:|---:|---:|
| 0x672, unrestricted A32 | 4,096 | 3,558 | 538 | 4,061 |
| 0x672, mixed-width Thumb | 4,096 | 3,878 | 218 | 4,096 |
| 0xa39d, unrestricted A32 | 16,384 | 14,182 | 2,202 | 16,243 |
| 0xa39d, wide-only Thumb | 16,384 | 9,855 | 6,529 | 16,384 |

An additional 13,930 generated cases matched across every field, including 2,285 rejected words. The controls vary reserved destination bits in test/compare, register-offset memory, all bitfield positions and widths, shift-register operands, HVC immediates and adjacent invalid encodings. The exhaustive narrow Thumb check compares ID, size, text and explicit invalid status for all 59,392 narrow halfwords, of which 880 were invalid.

Opstone retries a noncanonical scalar word only when its normalized fields select the same internal opcode and operand recipe in the pinned table, and lowering returns the expected public ID. The allocation check follows the reference's feature predicates and applicable operand checks before classifying a fallback as invalid. Allocated instructions without implemented operand lowering can still report `Unsupported`. The two samples leave most of each 32-bit encoding space unchecked. Independent instruction tests also leave sequences involving IT/VPT to the stream corpus above.

```sh
cargo test --locked --offline --test arm_softfail
cargo build --release --locked --offline --example modes_probe
python3 tools/modes/check_arm_softfail.py --strict
python3 tools/modes/check_arm_wide.py
python3 tools/modes/exhaustive-thumb16.py
python3 tools/modes/differential.py --output target/arm-fixture-check
```

The wide-only comparison writes its per-field mismatches and counts to `target/arm-wide-sample/`. Its recorded differences comprise 141 direct BLX register sets. The new table-interpreter path also passed the AArch64 raw decoder sweep with 788,288 exact records, including 5,007 soft-fails.
