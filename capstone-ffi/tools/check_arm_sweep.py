#!/usr/bin/env python3
"""Compare independent ARM and Thumb input windows across 5.0.9 profiles and byte orders."""
import argparse
import random
from pathlib import Path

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
    "reads",
    "writes",
    "condition",
    "flags",
    "vector",
    "usermode",
    "writeback",
    "cps",
    "barrier",
    "operands",
)


def cases(count, seed):
    for mode in range(16):
        thumb = mode // 2 % 2 == 1
        step = 2 if thumb else 4
        endian = "big" if mode & 1 else "little"
        rng = random.Random(seed + thumb)
        for _ in range(count):
            data = b"".join(
                rng.getrandbits(step * 8).to_bytes(step, endian)
                for _ in range(4 // step)
            )
            yield "thumb" if thumb else "arm", mode, 0, data, None

        for size in range(4):
            # The first Thumb halfword starts a wide instruction in both orders.
            data = (0xF3EF).to_bytes(2, endian) + (0x8304).to_bytes(2, endian)
            for flags in (0, 4):
                yield "truncated", mode, flags, data[:size], None

        if mode // 2 in (4, 6):
            for mask in range(32):
                for cc in (0, 3, 14):
                    base = (
                        (cc << 28)
                        | 0x0120F000
                        | ((mask & 15) << 16)
                        | ((mask & 16) << 18)
                    )
                    for operand in range(16):
                        yield "msr_register", mode, 0, (base | operand).to_bytes(
                            4, endian
                        ), None
                    for bits in (0, 1, 4, 9, 10, 14, 20, 129, 136, 255):
                        for rotate in (0, 1, 6, 15):
                            word = base | (1 << 25) | (rotate << 8) | bits
                            yield "msr_immediate", mode, 0, word.to_bytes(
                                4, endian
                            ), None
        if mode // 2 in (5, 7):
            for selector in range(256):
                for base in (0xF3EF8300, 0xF38C8800, 0xF38C8C00):
                    w = base | selector
                    data = (w >> 16).to_bytes(2, endian) + (w & 0xffff).to_bytes(2, endian)
                    yield "thumb_status", mode, 0, data, None
            for cc in range(14):
                for selector in (0, 4, 0x21, 0x7f):
                    for first, second in ((0xF3EF, 0x8300), (0xF38C, 0x8800), (0xF38E, 0x8C00)):
                        halfwords = (0xBF08 | cc << 4, first, second | selector, 0x2001)
                        data = b"".join(h.to_bytes(2, endian) for h in halfwords)
                        yield "status_it", mode, 2, data, None
        if thumb:
            for half in (*range(0xBA80, 0xBAC0), *range(0xB600, 0xB620)):
                for prefix in ((), (0xBF08,), (0xBF0C,)):
                    data = b"".join(
                        h.to_bytes(2, endian) for h in (*prefix, half, 0x2001, 0x2002)
                    )
                    yield "thumb_system", mode, 2, data, None
            for op in range(16):
                for high in (0, 0x8000):
                    for arg in (0x0123, 0x4DBE, 0x4FB1, 0x7FF1):
                        data = (0xEA10 | op << 5).to_bytes(2, endian) + (
                            arg | high
                        ).to_bytes(2, endian)
                        yield "shifted_register", mode, 0, data, None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--random-count", type=int, default=2048)
    parser.add_argument("--seed", type=lambda x: int(x, 0), default=0x503200)
    parser.add_argument("--reference", type=Path, default=WORK / "reference")
    parser.add_argument("--output", type=Path, default=WORK / "arm-sweep")
    a = parser.parse_args()
    a.strict_raw = True
    raise SystemExit(
        0
        if compare(a, "arm_sweep", lambda: cases(a.random_count, a.seed), FIELDS)
        else 1
    )
