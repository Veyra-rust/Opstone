#!/usr/bin/env python3
"""Check XCore parcels, compound decoding, memory details, cursors and mode options."""
import argparse
from pathlib import Path
import re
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
    "operands",
    "operand_queries",
)


def client_bytes():
    client = (WORK / "upstream/tests/test_xcore.c").read_text()
    escaped = re.search(r'#define XCORE_CODE "([^"]+)"', client)[1]
    return bytes.fromhex(escaped.replace("\\x", ""))


def cases():
    fixture = client_bytes()
    for mode in range(2):
        for half in range(65536):
            yield "short", mode, 0, half.to_bytes(2, "little"), None
        for n in range(len(fixture) + 1):
            for flags in (2, 6):
                yield "client", mode, flags, fixture[:n], None
        for prefix in (0xF000, 0xF400, 0xF800, 0xFC00):
            for high in range(0, 65536, 4):
                # Vary both parcels while covering high opcode selectors and compressed fields.
                low = prefix | ((high * 7 + (high >> 6)) & 0x3FF)
                yield "long", mode, 0, (low | high << 16).to_bytes(4, "little"), None
        for high_op in range(32):
            for selector in (0x7EC, 0x7FC, 0x7ED, 0x7EE, 0x7EF):
                high = high_op << 11 | selector
                for reg_code in (0, 26, 27, 28, 29, 30, 31):
                    for fields in (0, 0x10, 0x2B, 0x3F):
                        low = 0xF800 | reg_code << 6 | fields
                        yield "compound", mode, 0, (low | high << 16).to_bytes(
                            4, "little"
                        ), None
        seed = 0x716F3420
        for _ in range(12000):
            seed = (seed * 1664525 + 1013904223) & 0xFFFFFFFF
            yield "seeded", mode, 0, seed.to_bytes(4, "little"), None
        for data in (b"", b"\x00", b"\x00\xf8", b"\x00\xf8\xaa", b"\xff" * 12, fixture):
            for flags in (2, 6):
                yield "stream", mode, flags, data, None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=WORK / "reference")
    parser.add_argument("--output", type=Path, default=WORK / "xcore")
    parser.set_defaults(strict_raw=True)
    raise SystemExit(not compare(parser.parse_args(), "xcore", cases, FIELDS))
