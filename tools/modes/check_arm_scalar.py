#!/usr/bin/env python3
"""Compare ARM register-shifts, SIMD lane multiplies, status and exception transfers."""
from itertools import product

from check_arm_simd_memory import compare_cases


def encoding(mode, word):
    data = word.to_bytes(4, "little")
    return mode, data[2:] + data[:2] if mode.startswith("thumb") else data


def cases():
    # All data-processing operations and register shift types. MOV preserves a
    # separate count operand as well as the underlying shifted register.
    for op, shift, cond, rs, flags in product(
        range(16), range(4), (0, 14), (0, 2, 15), range(2)
    ):
        test = 8 <= op < 12
        if test and not flags:
            continue
        rn = 0 if op in (13, 15) else 1
        rd = 0 if test else 6
        word = cond << 28 | op << 21 | flags << 20 | rn << 16 | rd << 12
        yield encoding("arm", word | rs << 8 | shift << 5 | 0x13)
    for shift, n in product(range(4), range(32)):
        yield encoding("arm", 0xE1A01002 | n << 7 | shift << 5)

    for mode, profile, load, rn, rt in product(
        ("arm", "thumb"),
        ("", "+v8", "+mclass", "+v8+mclass"),
        range(2),
        range(16),
        range(16),
    ):
        yield encoding(mode + profile, 0xEEE00A10 | load << 20 | rn << 16 | rt << 12)
    for addressing, update, n in product(range(4), range(2), range(32)):
        yield encoding("arm", 0xF84D0500 | addressing << 23 | update << 21 | n)
        yield encoding(
            "arm", 0xF8100A00 | addressing << 23 | update << 21 | (n & 15) << 16
        )
        if addressing in (1, 2):
            tag = 0xE9800000 if addressing == 1 else 0xE8000000
            yield encoding("thumb", tag | 0xDC000 | update << 21 | n)
            yield encoding("thumb", tag | 0x10C000 | update << 21 | (n & 15) << 16)
        if update:
            yield encoding("arm", 0xF8300000 | addressing << 23 | (n & 15) << 16 | n)

    for addressing, load, update, rn, mask in product(
        range(4), range(2), range(2), (0, 13, 15), (0, 1, 5, 0x8001)
    ):
        yield encoding(
            "arm",
            0xE8400000 | addressing << 23 | update << 21 | load << 20 | rn << 16 | mask,
        )

    # Multiply by element, sampling every admissible source scalar register
    # and lane for both D/Q destinations and the i16, i32 and f32 variants.
    for mode, (size, f), q, d, scalar in product(
        ("arm", "thumb"),
        ((1, 0), (2, 0), (2, 1)),
        range(2),
        (0, 2, 14, 16, 30),
        range(32),
    ):
        tag = (0xF2800840 | q << 24) if mode == "arm" else (0xEF800840 | q << 28)
        yield encoding(
            mode,
            tag
            | size << 20
            | f << 8
            | (d >> 4) << 22
            | (d & 15) << 12
            | 2 << 16
            | (scalar & 15)
            | (scalar >> 4) << 5,
        )


if __name__ == "__main__":
    compare_cases(__doc__, cases, "arm-scalar-coverage")
