# Thumb low-overhead loops and M-profile Vector Extension

Opstone matched all 1,536 applicable upstream Thumb fixture records for low-overhead loops, vector memory, vector-predicate setup and the related status-memory transfers. The independent mutation and stream check compares both Thumb byte orders to Capstone 6.0.0-alpha12 at revision `3fac3cfada378a610c23c39cc027df449c27f5be`.

| Corpus | Compared | Differences |
|---|---:|---:|
| Upstream legacy ARM fixtures, selected Thumb families | 765 | 0 |
| Upstream YAML fixtures, selected Thumb families | 771 | 0 |
| Focused accepted encodings, both byte orders | 23,470 | 0 |
| Focused rejected encodings, both byte orders | 10,348 | 0 |
| Full VPT/VPST streams, both byte orders | 146 | 0 |

The focused check takes each selected Thumb fixture word, flips each encoding bit, and substitutes boundaries in the register and immediate fields. Both engines decode at `0x1002` or `0xfffffff0`. It compares numeric ID, instruction size, exact text, structured operands and access, register sets, condition, predicate fields, writeback, flags, flow and direct target. For each rejected four-byte word, it requires Opstone's `Invalid` result. Mutations that decode to a different family are counted separately. In the original run there were 8,588 such cases. The general harness checks the independent application, fixture and random corpora in their original profiles.

## Decoding and state

- `DLS`, `WLS`, `LE`, `DLSTP`, `WLSTP`, `LETP` and `LCTP` retain the reference IDs. A direct loop target uses the Thumb instruction address plus four and wraps to 32 bits. The `VCTP` tail-predicate instruction retains its count register and can itself be predicated. The record retains explicit LR operands and the encoded element type in the mnemonic. WLS and loop-end instructions expose conditional flow.
- MVE vector transfers expose scalar or vector address bases, gather/scatter indices, the `UXTW` scaling amount, displacement, pre/post-indexing and writeback. Interleave instructions expose a typed Q-register list. An interleave that would cross Q7 is rejected. The related VPR, P0, FPSCR and floating-point security-context saves and restores expose the status register and a scalar address.
- `Instruction::predicate_mask` exposes the reference mask on an IT, VPT or VPST instruction. `Instruction::vector_predicate` exposes Then or Else on each predicated vector instruction. The iterator carries these slots automatically, including for mixed-width instructions. `decode_one` starts with empty state. `decode_next` accepts a caller-owned `StreamState`; a truncated or invalid instruction leaves it available for retry. Successfully decoding at a discontinuous address starts a new block. Both byte orders fetch a wide instruction as two ordered halfwords.
- The stream check exercises every nonzero mask for VPT and VPST. Its bodies include MVE arithmetic, modified immediates and memory transfers, scalar instructions, nested VPT, scalar IT, and scalar VFP instructions inside a vector block. The last case follows the pinned scalar VFP decoder's interpretation of a vector slot as a scalar condition. The native tests separately check discontinuities, retry after failure, 32-bit address wrap, malformed register lists and the M-class interworking restriction.

## Reproduction

From the project root, use a native compiler and the pinned C checkout for the oracle.

```sh
tools/modes/build-reference.sh /Volumes/owc/capstone
cargo test --locked --offline --test thumb_mve --test arm
cargo build --locked --offline --release --example modes_probe
python3 tools/modes/differential.py --reference /Volumes/owc/capstone --output target/milestone3-arm-diff
python3 tools/modes/check_thumb_mve.py --reference /Volumes/owc/capstone --general target/milestone3-arm-diff
```

The focused script exits unsuccessfully on any mismatch and writes the comparison counts, fixture subtotals and per-field diagnostics in `target/thumb-mve/`. It uses fresh oracle handles for independent requests. The broad report also includes unimplemented families. At this checkpoint the arithmetic comparison, conversion, reduction, widening shift and complex rotation families still had gaps. The subsequent arithmetic pass covers these families and extends the predicate streams. [Updated coverage](arm-arithmetic.md)

In the original general Thumb run 5,357 of 5,861 valid legacy instructions decoded, with 5,290 exact records. Of 5,947 valid YAML instructions, 5,433 decoded and 5,364 had exact records. All 45 compiled Thumb instructions, seven upstream iterator instructions and their streams matched.

`python3 tools/gen_arm_simd.py /Volumes/owc/capstone` reads the pinned objects with `git show`. The input includes ARM's generated disassembler, assembly-writer, instruction, operand-mapping and feature metadata. The output under `src/arm/simd/` includes Thumb allocation tables, MVE addressing and predicate descriptors, and register restrictions. Repeating generation produced byte-identical files. The runtime uses the Rust table interpreter. See [attribution and licensing](../NOTICE).
