# SystemZ on Capstone 5.0.9

The native entry point is `opstone::systemz::SystemZ`. Its instruction records expose the address, size, stable instruction ID, ordered operands, condition-code field, implicit registers and groups. A memory operand can carry an index register, a constant length or a register-supplied length. The C adapter exposes the same values through `cs_sysz`. The release accepts mode zero and `CS_MODE_BIG_ENDIAN` and reads instructions in big-endian order for both.

The first two bits select a two-, four- or six-byte instruction. The table interpreter decodes up to 48 bits. The 394 operand recipes assemble fields, sign-extend displacements, apply register-class constraints and resolve halfword-scaled branch offsets at the instruction address. The formatter uses the selected opcode's layout. A zero base and index with no length yields an immediate displacement in the public operand list, as in 5.0.9.

## Verification

Against Capstone `022575848782a4801fd150fdbc927effcbca0864`, all **461,578** bulk and iterator requests matched byte for byte on the published fields and final cursor. The reference produced records for 214,650 requests. The comparison covers the ID and name, address, size, bytes, separate text fields, groups, implicit reads and writes, register-access query status, condition, typed operands and operand queries. It exercises detail on and off, mode zero and big endian, negative branch offsets, address wrapping, skip-data and truncated streams.

| Corpus | Requests | Exact |
| --- | ---: | ---: |
| All 2,865 upstream SystemZ fixture rows through both C APIs | 5,730 | 5,730 |
| Table-path witnesses and operand variations | 92,760 | 92,760 |
| Every two-byte input in both accepted modes | 262,144 | 262,144 |
| Seeded six-byte windows | 98,304 | 98,304 |
| Branch masks and signed-offset boundaries | 1,152 | 1,152 |
| Mixed-length streams, skip-data and every truncation point | 1,488 | 1,488 |

The release declares 2,345 nonzero public instruction IDs. Its 2,089 distinct decoder-leaf opcodes map to **2,074** distinct public IDs. The test derives that set independently from the pinned mapping and requires a verified witness for every ID in it. The other 271 enum values have no leaf that emits them in this release. Each fixture also matched its assembly after normalizing whitespace and numeric radix. The unmodified SystemZ Python client produced 61 matching lines.

## Release throughput

The corpus starts with the original SystemZ C client's nine instructions, followed by one reference-selected example per emitted ID. It contains 2,083 instructions in 10,828 bytes, SHA-256 `816451766af730414549d96acd91cd75c53abe5eb80c614030a1b4914676b54e`. Each median uses five samples of 100 traversals after warm-up on an Apple M4 running arm64 macOS 27.3. Native formatting reuses decoded records. Both C iterators produce text and full public detail and must agree on their checksum.

| Operation | Million instructions/s |
| --- | ---: |
| Native structured decode | 2.32 |
| Native formatting | 19.14 |
| Native decode and format | 2.04 |
| Opstone C iterator | 1.24 |
| Reference C iterator | 2.28 |

## Reproduction

Run from the crate root with a checkout containing the pinned Capstone commit. Regeneration reads the stable disassembler tables, writer and mapping directly from the Git object. A host C compiler extracts the writer layouts during regeneration. Cargo consumes the checked-in tables offline.

```sh
sh capstone-ffi/tools/prepare-reference.sh /path/to/capstone
python3 tools/stable/gen_systemz.py /path/to/capstone --check
cargo test --locked --offline --test systemz
cargo build --release --locked --offline --manifest-path capstone-ffi/Cargo.toml --target-dir target/stable-abi/rust
python3 capstone-ffi/tools/check_systemz.py
python3 capstone-ffi/tools/binding_clients.py
python3 capstone-ffi/tools/clients.py --strict
cargo build --release --locked --offline --example probe
python3 capstone-ffi/tools/benchmark_systemz.py --rounds 100 --samples 5
```
