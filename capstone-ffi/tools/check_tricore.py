#!/usr/bin/env python3
"""Compare TriCore public records on every 16-bit encoding, selector witnesses, and release fixtures."""
import argparse
from pathlib import Path
import re

from mips_selectors import leaf_inputs
from stream_corpus import WORK, compare

PROFILES = ["110", "120", "130", "131", "160", "161", "162"]
FIELDS = (
    "id",
    "size",
    "pc",
    "mnemonic",
    "op_str",
    "bytes",
    "insn_name",
    "groups",
    "implicit_read",
    "implicit_write",
    "access_status",
    "reads",
    "writes",
    "flags",
    "operands",
    "queries",
)


def cases(quick=False):
    for f in sorted((WORK / "upstream/suite/MC/TriCore").glob("*.cs")):
        lines = f.read_text().splitlines()
        mode = PROFILES.index(re.search(r"CS_MODE_TRICORE_(\d+)", lines[0])[1]) + 1
        for line in lines[1:]:
            if m := re.match(r"\s*((?:0x[0-9a-fA-F]{2}\s*,?\s*)+)=\s*(.+)", line):
                data = bytes.fromhex("".join(re.findall(r"0x([0-9a-fA-F]{2})", m[1])))
                yield "fixture", mode, 8, data, " ".join(m[2].split())
    tables = leaf_inputs(
        WORK / "upstream/arch/TriCore/TriCoreGenDisassemblerTables.inc", 3
    )
    for mode in range(12):
        for name, words in tables.items():
            n = int(name[-2:]) // 8
            for w in words:
                yield "selectors", mode, 0, (w & ((1 << (8 * n)) - 1)).to_bytes(
                    n, "little"
                ), None
        for n in range(9):
            for flags in (2, 6):
                yield "streams", mode, flags, bytes.fromhex("000009ff0829ffff")[
                    :n
                ], None
        if quick:
            continue
        if mode <= 8:
            for word in range(0, 65536, 2):
                yield "short", mode, 0, word.to_bytes(2, "little"), None
            state = 0xD11A0C3
            for _ in range(12000):
                state = (1664525 * state + 1013904223) & 0xFFFFFFFF
                yield "seeded_long", mode, 0, (state | 1).to_bytes(4, "little"), None


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "tricore")
    p.add_argument("--quick", action="store_true")
    p.set_defaults(strict_raw=True)
    args = p.parse_args()
    raise SystemExit(
        not compare(
            args,
            "tricore",
            lambda: cases(args.quick),
            FIELDS,
            fixture_normalize=lambda t: " ".join(t.split()),
        )
    )
