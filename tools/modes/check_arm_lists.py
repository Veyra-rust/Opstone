#!/usr/bin/env python3
"""Check VFP multiple transfers, SIMD table lookups and security register lists."""
from itertools import product
from check_arm_scalar import encoding
from check_arm_simd_memory import compare_cases


def cases():
    for mode, first, count, base, template, d in product(
        ("arm", "thumb", "thumb+mclass+v8"),
        (0, 7, 16, 30, 31),
        (0, 1, 2, 3, 17, 32, 33, 64, 255),
        (1, 13, 15),
        (0xEC800A00, 0xECB00A00, 0xED200A00, 0xED300A00),
        range(2),
    ):
        rfields = (
            ((first & 15) << 12 | (first >> 4) << 22)
            if d
            else ((first >> 1) << 12 | (first & 1) << 22)
        )
        yield encoding(mode, template | rfields | d << 8 | base << 16 | count)

    for mode, first, n, extend in product(
        ("arm", "thumb"), range(32), range(4), range(2)
    ):
        w = (
            (0xF3B00800 if mode == "arm" else 0xFFB00800)
            | (first & 15) << 16
            | (first & 16) << 3
            | n << 8
            | extend << 6
        )
        yield encoding(mode, w)

    for mode, width, rd, rm in product(
        ("arm", "thumb"), (0, 1, 2), (0, 1, 28, 29, 30, 31), (0, 15, 16, 31)
    ):
        w = (
            (0xF3B20300 if mode == "arm" else 0xFFB20300)
            | width << 18
            | (rd & 15) << 12
            | (rd & 16) << 18
            | (rm & 15)
            | (rm & 16) << 1
        )
        yield encoding(mode, w)

    for mode, mask in product(
        ("thumb", "thumb+v8", "thumb+v8+mclass"),
        (0, 1, 7, 0x1000, 0x2000, 0x4000, 0x8000, 0xDFFF, 0xFFFF),
    ):
        yield encoding(mode, 0xE89F0000 | mask)


if __name__ == "__main__":
    compare_cases(__doc__, cases, "arm-register-list-coverage")
