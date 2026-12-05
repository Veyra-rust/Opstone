#!/usr/bin/env python3
"""Compare NEON and MVE immediate records with the pinned ARM backend."""
from itertools import product
from check_arm_simd_memory import compare_cases


def cases():
    # Exercise all 8192 immediate/op/cmode combinations for all operand forms.
    # Rotate through the entire register file, covering each bank and odd Qd.
    for mode, q, op, cmode, byte in product(
        ("arm", "thumb", "thumb+mclass"), range(2), range(2), range(16), range(256)
    ):
        d = byte & 31
        arm = mode == "arm"
        w = 0xF2800010 if arm else 0xEF800010
        w |= (byte >> 7) << (24 if arm else 28)
        w |= ((byte >> 4) & 7) << 16 | (byte & 15)
        w |= (d >> 4) << 22 | (d & 15) << 12
        w |= cmode << 8 | q << 6 | op << 5
        b = w.to_bytes(4, "little")
        yield mode, b if arm else b[2:] + b[:2]


if __name__ == "__main__":
    compare_cases(__doc__, cases, "arm-simd-immediate-coverage")
