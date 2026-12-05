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

## Remaining coverage outside the fixtures

The independent seeded corpus contains 4,096 four-byte windows per mode. Opstone decoded **3,402 of 3,558** accepted A32 windows and **3,861 of 3,878** accepted Thumb windows. All jointly decoded texts matched. The 35 A32 direct BLX register-set differences were the only field differences on jointly decoded records.

The remaining accepted words include noncanonical scalar test/compare, bitfield, data-processing and memory-transfer encodings. For the rejected words, 486 A32 windows and 174 Thumb windows returned `Unsupported` instead of `Invalid`. No rejected reference word in this sample produced a native instruction. These counts describe the measured instruction windows and leave broader allocation and soft-fail coverage open.
