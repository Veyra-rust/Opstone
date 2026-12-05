#!/usr/bin/env python3
"""Compare independently seeded A32 words and wide-only Thumb words against Capstone."""

from random import Random

from check_arm_scalar import encoding
from check_arm_simd_memory import compare_cases


def cases():
    for mode in ("arm", "thumb"):
        rng = Random(0xA39D)
        for _ in range(16_384):
            word = rng.getrandbits(32)
            if mode == "thumb":
                word = rng.randrange(0xE800, 0x10000) << 16 | (word & 0xFFFF)
            yield encoding(mode, word)


if __name__ == "__main__":
    compare_cases(__doc__, cases, "arm-wide-sample")
