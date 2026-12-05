# A32 DSP and Thumb M-profile arithmetic

Opstone decoded 3,664 of 3,723 valid A32 legacy fixture records and 5,745 of 5,861 valid Thumb legacy records. Every decoded Thumb fixture matched Capstone 6.0.0-alpha12 in the fields checked below. A32 text matched throughout. Three direct A32 BLX cases in each upstream suite retain Opstone’s existing SP read and LR write, while this Capstone opcode reports empty sets.

| Corpus | Capstone decoded | Opstone decoded | Exact text | Exact structured record |
|---|---:|---:|---:|---:|
| Legacy A32 | 3,723 | 3,664 | 3,664 | 3,661 |
| YAML A32 | 3,838 | 3,779 | 3,779 | 3,776 |
| Legacy Thumb | 5,861 | 5,745 | 5,745 | 5,745 |
| YAML Thumb | 5,947 | 5,824 | 5,824 | 5,824 |
| Compiled A32 and Thumb | 87 | 87 | 87 | 87 |
| Upstream iterator A32 and Thumb | 19 | 19 | 19 | 19 |

The YAML Thumb suite also supplied one truncated buffer. Both engines rejected it. The compiled and iterator streams matched. The harness compares instruction ID, size, mnemonic and operand text, operand types, values, shifts, lanes, access, register sets, scalar and vector predicates, writeback and flags. It derives flow and direct targets from the reference instruction groups, decoded operands and address. For example, an exchange using PC as the source can resolve a target from the pipelined PC.

The following register-list, synchronization and long-shift pass completes the accepted upstream fixture set. [Current fixture results and independent samples](arm-fixtures.md)

## Arithmetic, predicates and special registers

- MVE comparisons preserve the condition separately from the vector or scalar source operands. The fixed-point conversion decoder validates the fractional scale, Q-register bank and register alignment before selecting the MVE or Advanced SIMD interpretation of the word.
- Reductions retain the canonical instruction ID when the printer selects a shorter mnemonic such as `vmlalv`. A paired result has separate even and odd GPR operands. Complex rotations, widening shifts and vector duplication expose their actual rotation, shift count and step as integer operands.
- Lane transfers identify the vector register and index. A two-lane transfer retains both positions, including when a destination is read and written. The comparison includes mixed arithmetic and lane-transfer streams inside every IT mask for EQ and NE and every VPT/VPST mask in both byte orders.
- A32 and Thumb DSP arithmetic share the generated register and access descriptors. Pack and saturate instructions retain the shift on the source register. The M-profile MRS/MSR operand exposes its numeric encoding, original selector, mask and optional symbolic name. Banked-register operands use their own register namespace. Raw selectors with no name remain available numerically.

## Verification

The arithmetic sweep matched all **13,648** cases, including **11,632** accepted instructions and **2,016** rejected words. It exercises register boundaries, odd result pairs, fraction lengths, reserved FP comparison conditions, rotations, all architectural M-profile status selectors, all banked selectors, every DSP shift count and overlapping instruction interpretations.

The loop, MVE memory and predicate suite matched **34,036** independent cases and streams. These comprised **23,470** decoded words, **10,348** invalid words and **218** streams. The original 1,536 upstream fixture records for these families still matched. The scalar sweep matched 7,904 records, and the exhaustive narrow Thumb check matched all 59,392 halfwords. The arithmetic and MVE scripts write field-level mismatches as JSON Lines alongside their count summaries.

```sh
tools/modes/build-reference.sh /Volumes/owc/capstone
cargo build --release --locked --offline --example modes_probe
cargo test --locked --offline --test arm_arithmetic --test thumb_mve --test arm_scalar
python3 tools/modes/differential.py --reference /Volumes/owc/capstone --output target/arm-fields
python3 tools/modes/check_arm_arithmetic.py --strict
python3 tools/modes/check_thumb_mve.py --general target/arm-fields
python3 tools/modes/check_arm_scalar.py --strict
python3 tools/modes/exhaustive-thumb16.py
```

The generator reads Git objects at revision `3fac3cfada378a610c23c39cc027df449c27f5be`. Running `python3 tools/gen_arm_simd.py /Volumes/owc/capstone` twice produced byte-identical output for all the checked-in Arm SIMD/DSP tables. Instruction and system-register identities, feature predicates, operand field descriptions, register ties and aliases come from those inputs. The Rust runtime uses its own table interpreter and operand lowering. [Attribution](../NOTICE)

At the arithmetic checkpoint, residual fixture gaps included Advanced SIMD table lookups, vector stack save/restore, widening NEON shifts, A32 swap and acquire/release/exclusive memory operations. Thumb also had gaps for security-context register clear, conditional-select aliases and M-profile long scalar shifts. The fixture table measures the named inputs. In the separate 4,096-word sample per mode, Opstone decoded 3,385 of 3,558 accepted A32 words and 3,857 of 3,878 accepted Thumb words. Its conservative fallback classifies some rejected words as unsupported. [General comparison method](multimode-results.md)
