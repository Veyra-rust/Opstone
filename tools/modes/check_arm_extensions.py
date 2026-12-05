#!/usr/bin/env python3
"""Check ARM synchronization transfers, Thumb selects, and overlapping long shifts."""
from itertools import product

from check_arm_scalar import encoding
from check_arm_simd_memory import compare_cases


def cases():
    # Nonexclusive doubleword transfers accept adjacent GPRs starting on an
    # odd register, while exclusive pairs select an even architectural pair.
    for base, rd, rn in product(
        (0xE1C000F0, 0xE1C000D0, 0xE06000F0, 0xE04000D0), range(16), (0, 13, 15)
    ):
        yield encoding("arm", base | rn << 16 | rd << 12)
    # Address, size and acquire/release fields on the fixed-address transfers.
    for mode, group, rs, rn, rt in product(
        ("arm", "arm+v8"), range(4), (0, 7, 13, 14, 15), (1, 13, 15), (0, 3, 15)
    ):
        for base in (0xE1900C9F, 0xE1900E9F, 0xE1900F9F):
            yield encoding(mode, base | group << 21 | rn << 16 | rs << 12)
        for base in (0xE180FC90, 0xE1800E90, 0xE1800F90):
            yield encoding(
                mode,
                base
                | group << 21
                | rn << 16
                | (rt << 12 if (base >> 12) & 15 == 0 else 0)
                | rs,
            )
    for mode, group, rn, rt, rs in product(
        ("thumb", "thumb+v8"), range(4), (0, 13, 15), (0, 3, 14), (1, 13, 14, 15)
    ):
        for group_offset, exclusive in [(4, True), (8, False), (12, True)]:
            word = 0xE8C00000 | rn << 16 | rt << 12 | (group + group_offset) << 4
            word |= (rs << 8) if group == 3 and exclusive else 0xF00
            yield encoding(mode, word | 0xF if not exclusive else word | rs)
            yield encoding(mode, word | (1 << 20) | 15)
    for op, r, n, m, cc in product(
        range(4), (1, 13, 15), (0, 2, 13, 15), (0, 2, 13, 15), range(16)
    ):
        yield encoding(
            "thumb+v8+mclass", 0xEA508000 | op << 12 | r << 8 | n << 16 | m | cc << 4
        )
    for template, hi, lo, rm in product(
        (0xEA50412D, 0xEA5E410D, 0xEA5F832D, 0xEA5F418D),
        range(8),
        range(8),
        (0, 13, 15),
    ):
        yield encoding(
            "thumb+v8+mclass",
            (template & ~(7 << 9 | 7 << 17 | 15 << 12)) | hi << 9 | lo << 17 | rm << 12,
        )
    for template, n, hi in product(
        (0xEA5051EF, 0xEA5E21CF, 0xEA5E4F7F, 0xEA5F17CF), range(32), range(8)
    ):
        yield encoding(
            "thumb+v8+mclass",
            (template & ~(3 << 6 | 7 << 12 | 7 << 9))
            | (n & 3) << 6
            | (n >> 2) << 12
            | hi << 9,
        )
    for mode, w, m in product(("arm", "thumb"), (0xFE000899, 0xFE01087A), range(16)):
        yield encoding(mode, (w & ~15) | m)
    for n in range(16):
        yield encoding("arm", 0xE1600070 | n)
        yield encoding("thumb", 0xF7F08000 | n << 16)
        yield encoding("thumb", 0xF3DE8F00 | n)
        yield encoding("thumb", 0xF7F0A135 | n << 16)


if __name__ == "__main__":
    compare_cases(__doc__, cases, "arm-extension-coverage")
