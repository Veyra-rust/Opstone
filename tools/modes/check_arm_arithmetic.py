#!/usr/bin/env python3
"""Compare decoded operands for Thumb M-profile status, vector arithmetic and scalar DSP."""
from itertools import product

from check_arm_scalar import encoding
from check_arm_simd_memory import compare_cases


def cases():
    # All architectural SYSm values and DSP bit-mask encodings. Unknown
    # selectors may be accepted by the oracle with a numeric operand.
    for mode, reg, selector in product(
        ("thumb+mclass", "thumb+mclass+v8"), (0, 14, 15), range(256)
    ):
        yield encoding(mode, 0xF3EF8000 | reg << 8 | selector)
        for bits in range(4):
            yield encoding(mode, 0xF3808000 | reg << 16 | bits << 10 | selector)

    # All banked-register selectors, including reserved banks. R and M
    # profiles can give the same wide Thumb word a different interpretation.
    for selector, gpr in product(range(64), (0, 12)):
        for mode, word in (
            ("arm", 0xE1000200 | gpr << 12 | (selector & 15) << 16),
            ("arm", 0xE120F200 | gpr | (selector & 15) << 16),
            ("thumb", 0xF3E08020 | gpr << 8 | (selector & 15) << 16),
            ("thumb", 0xF3808020 | gpr << 16 | (selector & 15) << 8),
        ):
            if mode == "arm":
                word |= (selector & 16) << 4 | (selector & 32) << 17
            else:
                word |= (selector & 16) | (selector & 32) << 15
            yield encoding(mode, word)

    # Exercise each encoded shift amount independently in the A32 and
    # split-field Thumb DSP formats, including the ASR #32 alias.
    for amount, upper in product(range(32), range(4)):
        for w in (0xE6822013, 0xE6822053, 0xE6A0801A, 0xE6E0805A):
            cond = (0, 1, 14, 15)[upper]
            yield encoding("arm", (w & 0x0FFFFFFF) | amount << 7 | cond << 28)
        for w in (0xEAC20203, 0xEAC20223, 0xF30A0800, 0xF38A0801):
            yield encoding(
                "thumb", w | (amount & 3) << 6 | (amount >> 2) << 12 | upper << 8
            )
    mve = "thumb+mclass+v8"
    # All element fractions and boundary banks for MVE and the overlapping
    # NEON D/Q conversions, including the modified-immediate retry region.
    for w, imm, high_d, high_m in product(
        (0xEFBF2C5E, 0xEFBF0F50, 0xEFBF0FF0, 0xFFBF0F70), range(64), range(2), range(2)
    ):
        word = (w & ~0x007F0020) | (imm << 16) | (high_d << 22) | (high_m << 5)
        yield encoding(mve, word)
    for w, imm, d, m in product(
        (0xF2FF0F30, 0xF2FF0F70), range(32, 64), range(4), range(4)
    ):
        yield encoding("arm", (w & ~0x003FF00F) | imm << 16 | d << 12 | m)
    # Non-accumulating and accumulating reductions; the odd destination
    # decoder accepts R1..R11. The first member can extend through LR.
    for w, lo, hi, n, m in product(
        (0xEE8C0F04, 0xEE8C0F24, 0xEE880E02, 0xEEF00E0E),
        range(8),
        range(8),
        (0, 7),
        (0, 7),
    ):
        mask = 7 << 13 | 7 << 20 | 7 << 17 | 7 << 1
        yield encoding(mve, (w & ~mask) | lo << 13 | hi << 20 | n << 17 | m << 1)
    # Encoded vector comparison condition bits, both register operand forms,
    # and reserved floating-point predicate combinations.
    for w, code, n, m in product(
        (0xFE310F08, 0xFE010F02, 0xFE011F02, 0xFE310F4D), range(8), (0, 7), (0, 7)
    ):
        scalar = bool(w & 0x40)
        bit = 5 if scalar else 0
        mask = 1 << 12 | 1 << 7 | 1 << bit | 7 << 17 | (15 if scalar else 7 << 1)
        value = (
            (w & ~mask)
            | (code >> 2) << 12
            | (code & 1) << 7
            | ((code >> 1) & 1) << bit
            | n << 17
            | (m if scalar else m << 1)
        )
        yield encoding(mve, value)
    for w, rotation, qd, qm in product(
        (0xFC82484E, 0xEE320E05, 0xFCA0084A, 0xEE0E6F0A), range(4), range(8), range(8)
    ):
        # Bit 12 or 24 controls the two-way forms; bit zero contributes to
        # the four-way MVE multiply.
        yield encoding(
            mve,
            (w & ~(7 << 13 | 7 << 1 | 1 << 12 | 1))
            | qd << 13
            | qm << 1
            | (rotation >> 1) << 12
            | rotation & 1,
        )
    # The Q register high bit is illegal in MVE. Some rejected MVE
    # candidates are allocated to another Thumb-2 or VFP subtable.
    for w, qd, qm, bit in product(
        (0xEE302F04, 0xFE326F02, 0xEC078F0E, 0xEC116F14, 0xEE0F0F60, 0xEE1F0FEE),
        (0, 7),
        (0, 1, 10, 11),
        (0, 1),
    ):
        yield encoding(mve, (w & ~(7 << 13 | 15 | 1 << 22)) | qd << 13 | qm | bit << 22)
    for w, lane, reg in product((0xEE408B30, 0xEE790B30), range(16), (0, 7, 14)):
        mask = 3 << 5 | 1 << 21 | 1 << 16 | 15 << 12
        yield encoding(
            mve,
            (w & ~mask)
            | (lane & 3) << 5
            | (lane & 4) << 19
            | (lane & 8) << 13
            | reg << 12,
        )
    for w, reg in product((0xEE313E0B, 0xFE351E07), range(8)):
        yield encoding(mve, (w & ~(7 << 13)) | reg << 13)


if __name__ == "__main__":
    compare_cases(__doc__, cases, "arm-arithmetic-coverage")
