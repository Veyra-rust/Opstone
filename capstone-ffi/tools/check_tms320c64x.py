#!/usr/bin/env python3
"""Compare C64x field encodings, issue units, predicates, aliases and stream state."""
import argparse
from pathlib import Path
import re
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
    "condition",
    "functional_unit",
    "parallel",
    "operands",
    "operand_queries",
)


def client_bytes():
    client = (WORK / "upstream/tests/test_tms320c64x.c").read_text()
    return bytes.fromhex(
        re.search(r'#define TMS320C64X_CODE "([^"]+)"', client)[1].replace("\\x", "")
    )


def cases():
    fixture = client_bytes()
    patterns = leaf_inputs(
        WORK / "upstream/arch/TMS320C64x/TMS320C64xGenDisassemblerTables.inc"
    )["32"]
    for mode in range(8):
        endian = "big" if mode & 1 else "little"
        for word in patterns:
            yield "selectors", mode, 0, word.to_bytes(4, endian), None
            for selector in (
                0,
                0x1FE00,
                0x1F0000,
                0x03FE0000,
                0x1F800000,
                0x70001003,
                0xB0001002,
            ):
                yield "mutation", mode, 0, (word ^ selector).to_bytes(4, endian), None
        seed = 0x59A4E071
        for _ in range(12000):
            seed = (1664525 * seed + 1013904223) & 0xFFFFFFFF
            yield "seeded", mode, 0, seed.to_bytes(4, endian), None
        # Test all combinations of functional unit side, predicate, cross-path and parallel bits.
        for base in (0x01AC8840, 0x02903296, 0x0280469E, 0x053C83E6, 0x0B0C8B24, 0):
            for pred in range(16):
                for flags in (0, 1, 2, 3, 0x1000, 0x1001, 0x1002, 0x1003):
                    word = (base & ~0xF0001003) | (pred << 28) | flags
                    yield "units", mode, 0, word.to_bytes(4, endian), None
        stream = b"".join(
            int.from_bytes(fixture[i : i + 4], "big").to_bytes(4, endian)
            for i in range(0, len(fixture), 4)
        )
        for n in range(len(stream) + 1):
            for flags in (2, 6):
                yield "stream", mode, flags, stream[:n], None
        for n in range(1, 9):
            yield "invalid_stream", mode, 6, bytes([255]) * n + stream[:8], None


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "tms320c64x")
    p.set_defaults(strict_raw=True)
    raise SystemExit(not compare(p.parse_args(), "tms320c64x", cases, FIELDS))
