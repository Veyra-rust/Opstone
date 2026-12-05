#!/usr/bin/env python3
"""Compare stable SystemZ public records, signed targets, aliases, length fields and streams."""
import argparse
import json
import re
from pathlib import Path
import random
from check_sparc import normalize
from mips_selectors import leaf_inputs
from stream_corpus import WORK, compare

FIELDS = (
    "id",
    "size",
    "pc",
    "mnemonic",
    "op_str",
    "bytes",
    "name",
    "groups",
    "implicit_reads",
    "implicit_writes",
    "access_status",
    "cc",
    "operands",
    "operand_queries",
)


def cases():
    for path in sorted((WORK / "upstream/suite/MC/SystemZ").glob("*.cs")):
        for line in path.read_text().splitlines():
            if line.startswith("0x"):
                hexes, expected = line.split(" = ", 1)
                yield "official", 0, 8, bytes(
                    int(x, 16) for x in hexes.split(",")
                ), expected.strip()
    leaves = leaf_inputs(
        WORK / "upstream/arch/SystemZ/SystemZGenDisassemblerTables.inc"
    )
    for mode in range(6):
        rng = random.Random(0x390)
        for width, words in leaves.items():
            bits = int(width)
            for word in words:
                data = (word & ((1 << bits) - 1)).to_bytes(bits // 8, "big")
                yield "table_paths", mode, 0, data, None
        if mode < 2:
            for word in range(65536):
                yield "short_words", mode, 0, word.to_bytes(2, "big"), None
        for _ in range(8192):
            yield "mixed_windows", mode, 0, rng.getrandbits(48).to_bytes(6, "big"), None
        for mask in range(16):
            for disp in (0, 1, 0x7FFF, 0x8000, 0x8001, 0xFFFF):
                yield "relative", mode, 0, bytes((0xA7, mask << 4 | 4)) + disp.to_bytes(
                    2, "big"
                ), None
        for stream in (
            "18015a01ffffec00800000d9",
            "18010000a7f4ffff",
            "e7ffffffffff1800",
        ):
            data = bytes.fromhex(stream)
            for n in range(len(data) + 1):
                for flags in (0, 2, 4, 6):
                    yield "stream", mode, flags, data[:n], None


def reachable_ids():
    """Each decoder-table leaf has a stable public ID. Some enum names are aliases only."""
    root = WORK / "upstream"
    files = root / "arch/SystemZ"
    leaves = set(
        re.findall(
            r"// Opcode: (\w+)",
            (files / "SystemZGenDisassemblerTables.inc").read_text(),
        )
    )
    mapping = dict(
        re.findall(
            r"SystemZ_(\w+), (SYSZ_INS_\w+),",
            (files / "SystemZMappingInsn.inc").read_text(),
        )
    )
    ids = dict(
        re.findall(
            r"^(SYSZ_INS_\w+) = (\d+)$",
            (root / "bindings/python/capstone/sysz_const.py").read_text(),
            re.M,
        )
    )
    return {int(ids[mapping[leaf]]) for leaf in leaves}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=WORK / "reference")
    parser.add_argument("--output", type=Path, default=WORK / "systemz")
    args = parser.parse_args()
    args.strict_raw = True
    exact = compare(args, "systemz", cases, FIELDS, fixture_normalize=normalize)
    report = json.loads((args.output / "summary.json").read_text())
    official = report["counts"]["official"]
    raise SystemExit(
        0
        if exact
        and set(report["decoded_ids"]) == reachable_ids()
        and official["fixture_rust_normalized"] == official["cases"]
        else 1
    )
