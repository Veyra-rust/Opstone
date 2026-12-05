#!/usr/bin/env python3
"""Compare scalar soft-fails, allocated boundaries, and ignored fields in A32 and T32."""

from itertools import product

from check_arm_scalar import encoding
from check_arm_simd_memory import compare_cases


def cases():
    for op, rd, shift in product(range(8, 12), range(16), (0, 4, 18, 29)):
        # For flag-only opcodes the destination is reserved. Include immediate
        # and both shifted-register encodings to exercise different recipes.
        base = 0xE0100000 | op << 21 | 3 << 16 | rd << 12
        for rhs in (2 | shift << 7, 0x215 | (shift & 3) << 5, 0x02000019):
            yield encoding("arm", base | rhs)
    for base, unused, rt, rn in product(
        (0xE19000B2, 0xE18000D2, 0xE09000F2, 0xE0A000B2),
        range(16),
        (0, 7, 14, 15),
        (0, 13, 15),
    ):
        yield encoding("arm", base | unused << 8 | rt << 12 | rn << 16)
    for mode, (arm, thumb), low, end in product(
        ("arm", "thumb"),
        (
            (0xE7C01012, 0xF3620100),
            (0xE7C0101F, 0xF36F0100),
            (0xE7A01052, 0xF3420100),
            (0xE7E01052, 0xF3C20100),
        ),
        range(32),
        range(32),
    ):
        if mode == "arm":
            yield encoding(mode, arm | low << 7 | end << 16)
        else:
            word = thumb | (low >> 2) << 12 | (low & 3) << 6 | end
            yield encoding(mode, word)
            yield encoding(mode, word | 0x04000020)
    for op, rd, rm, bad in product(
        (0xEA000000, 0xEA800000, 0xEB000000, 0xEBC00000),
        (0, 13, 15),
        (0, 13, 15),
        (0, 0x8000),
    ):
        yield encoding("thumb", op | 5 << 16 | rd << 8 | rm | bad)
    for mode, imm in product(("arm", "thumb"), (0, 1, 255, 256, 4095, 4096, 65535)):
        w = (
            0xE1400070 | (imm & 0xFFF0) << 4 | (imm & 15)
            if mode == "arm"
            else 0xF7E08000 | (imm >> 12) << 16 | (imm & 4095)
        )
        yield encoding(mode, w)
    # Unconditional, predicated and system encodings bordering invalid leaves.
    for mode, w in product(
        ("arm", "arm+v8", "thumb", "thumb+v8+mclass"),
        (0xF7F03000, 0xF3878B1D, 0xF11F44F7, 0xEF9EFCEF, 0xEF21F5EF),
    ):
        yield encoding(mode, w)


if __name__ == "__main__":
    compare_cases(__doc__, cases, "arm-softfail-coverage")
