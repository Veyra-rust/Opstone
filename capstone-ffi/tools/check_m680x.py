#!/usr/bin/env python3
"""Compare stable M680X pages, postbytes, truncated tails and streams in ten CPU modes."""
import argparse
from pathlib import Path
import re
from random import Random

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
    "reads",
    "writes",
    "register_access",
    "flags",
    "operands",
    "operand_queries",
)
NAMES = (
    "HD6301",
    "HD6309",
    "M6800",
    "M6801",
    "M6805",
    "M6808",
    "M6809",
    "M6811",
    "CPU12",
    "HCS08",
)
PAGES = {1: (16, 17), 5: (158,), 6: (16, 17), 7: (24, 26, 205), 8: (24,), 9: (158,)}


def client_bytes():
    src = (WORK / "upstream/tests/test_m680x.c").read_text().replace("\\\n", "")
    out = []
    for name in NAMES:
        s = re.search(r"^#define " + name + r"_CODE\s+((?:\s*\"[^\"]*\")+)", src, re.M)[
            1
        ]
        out.append(bytes(int(n, 16) for n in re.findall(r"\\x([a-fA-F0-9]{2})", s)))
    return out


def cases():
    for m, sample in enumerate(client_bytes()):
        for n in range(len(sample)):
            yield "client", m, 2, sample[n : n + 32], None
        for prefix in (b"", *(bytes([p]) for p in PAGES.get(m, ()))):
            for op in range(256):
                for tail in (
                    b"",
                    b"\xff",
                    b"\x11\x22",
                    b"\x05\xff\x80\x31\xff\x81\x7f",
                    b"\xae\xf3\xe1\x58\x75\x30",
                ):
                    yield "opcode", m, 8, prefix + bytes([op]) + tail, None
        rng = Random(0x6800 + m)
        for _ in range(3000):
            yield "seeded", m, 2, rng.randbytes(rng.randrange(1, 33)), None
        for op in {
            1: [b"\xa6", b"\x1f", b"\x34", b"\x11\x30", b"\x11\x38"],
            6: [b"\xa6", b"\x34", b"\x1e"],
            8: [b"\x04", b"\xb7", b"\xa6", b"\x18\x00", b"\x18\x02"],
        }.get(m, ()):
            for post in range(256):
                for size in (0, 1, 3, 7):
                    yield "postbyte", m, 0, op + bytes(
                        [post]
                    ) + b"\xef\x94\xac\xfe\x83\xff\xfd"[:size], None
        for flags in (0, 2, 6, 8):
            for data in (b"", b"\xff", sample[-9:]):
                yield "cursor", m, flags, data, None


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "m680x")
    p.set_defaults(strict_raw=True)
    raise SystemExit(not compare(p.parse_args(), "m680x", cases, FIELDS))
