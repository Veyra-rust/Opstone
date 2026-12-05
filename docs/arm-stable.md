# ARM and Thumb in the Capstone 5.0.9 C library

The release target is Capstone 5.0.9 at `022575848782a4801fd150fdbc927effcbca0864`. The C adapter uses the native Rust decoder with release-specific encoding selection. The ordinary Rust ARM API continues to use the development revision described in [the native compatibility report](multimode-results.md).

## Public record comparisons

A C client links separately to the release archive and to Opstone. It runs each request through both `cs_disasm` and `cs_disasm_iter`. It checks acceptance, PC, consumed bytes, size, ID and name, both text fields, groups, implicit and aggregate register sets, condition, flags, writeback in both public structures, post-index, system and vector metadata, and every active operand. The operand comparison includes register or immediate value, memory fields, shift type and amount, lane, access, and subtraction.

| Corpus | Requests | Accepted | Exact |
| --- | ---: | ---: | ---: |
| Seed `0x503200`, 2,048 windows per profile and byte order, plus focused cases | 122,944 | 112,208 | 122,944 |
| Seed `0x51a32`, 16,384 windows per profile and byte order, plus the same focused cases | 581,696 | 511,920 | 581,696 |
| Release ARM/Thumb selector witnesses, fixtures and boundary controls | 264,676 | 198,424 | 264,676 |

Each run tests A32 and Thumb with all combinations of the M-class and v8 mode flags in each byte order. Addresses include 0x1000 and UINT64_MAX−7. The focused cases cover A32 status-register masks, rotations and register sources, every 8-bit Thumb M-class status selector, IT blocks, shifted-register encodings, HLT and SETPAN, and zero- to three-byte input with skip-data on and off. The independent uniform windows also exercise rejected inputs. The default run reaches 168 public instruction IDs and the larger run reaches 286.

The release reports memory updates in `cs_arm.writeback`. The top-level `cs_detail.writeback` stays clear for the ARM records tested. A soft-failed M-class status-register selector can omit an internal operand and change the printed condition, text and operand count. The IT cases check these effects on successive instructions. Coprocessor and DSP forms that overlap later vector extensions are selected according to the release version.

All 5,691 official ARM fixtures also compare independently at their original address and with reversed byte order, unsigned immediates and a relocated address. The selector corpus adds indexed complex multiply, Q-register alignment, general-register transfers, saturating shifts, wide CPS and hints, shifts into PC, literal-load and prefetch overlaps, and release-specific coprocessor and crypto selection. [Overall compatibility inventory](compatibility.md)

## Instruction ID coverage

The release declares 471 nonzero instruction IDs before `ARM_INS_ENDING`. Its generated instruction map and explicit printer assignments reference 449 distinct IDs. The C oracle emitted all 449 on this corpus. For each ID the checker saves an input, profile, address, and byte-for-byte matching public record witness. The A32 subset had 112,284 accepted requests out of 135,220. Thumb had 86,140 out of 129,456. Endian comparisons reverse each Thumb halfword independently.

The 22 declaration-only IDs are ADDW, CSDB, DFB, ESB, FADDD, FADDS, FCMPZD, FCMPZS, FMDLR, FSUBD, FSUBS, MOVW, NEG, NOP, SEV, SEVL, SUBW, VACLE, VACLT, WFE, WFI and YIELD. For example, `esb.w` and `nop` report HINT. ID coverage establishes at least one exact encoding per assignable public ID. Other bit combinations, profile combinations and multi-instruction stream histories extend beyond the sampled cases.

The expanded printer check compared 2,134,900 requests through a fresh handle for each setting. Both libraries accepted 1,836,976. All records and allocator and formatter traces matched across normal and custom formatting, syntax choices and both C APIs. The 60,000-word-per-mode sweep exposed 18 earlier disagreements in coprocessor/M-profile overlaps and zero-valued replicated Thumb immediates. The public-record controls also vary nearby registers, list counts, shifts, profile flags and byte order.

## Reproduce

Run from the Opstone root with a C compiler, Python and Rust. The two libraries build in separate directories.

```sh
sh capstone-ffi/tools/prepare-reference.sh /Volumes/owc/capstone
cargo build --locked --offline --release --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_arm_selectors.py
python3 capstone-ffi/tools/check_arm_printers.py --allocations --require-records --random-count 60000
python3 capstone-ffi/tools/check_arm_sweep.py
python3 capstone-ffi/tools/check_arm_sweep.py --seed 0x51a32 --random-count 16384 --output target/stable-abi/arm-holdout
python3 capstone-ffi/tools/differential.py --arch ARM --strict
python3 capstone-ffi/tools/differential.py --arch ARM --strict --opposite-endian --unsigned --address 0xfffffffffffffff8
```

Reports in `target/stable-abi/arm-sweep` and `target/stable-abi/arm-holdout` include field totals, observed instruction IDs and mismatching request bytes. The M-class register-name map comes from the pinned release's `ARMGenSystemRegister.inc` and public register enumeration. The checked-in Rust table is sufficient for offline builds.

The selector checker writes `summary.json`, `mismatches.jsonl`, `witnesses.json`, and `id-coverage.json` under `target/stable-abi/arm-selectors`. It fails on a record mismatch or a missing assignable ID.
