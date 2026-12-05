#!/usr/bin/env python3
"""Measure the pinned MIPS32 MC corpus with a common little-endian encoding."""
import argparse
from check_mips import cases
from iterator_benchmark import measure


def corpus():
    words = []
    for kind, mode, _, data, _ in cases():
        if kind != "official":
            break
        if mode in (0, 1):
            if len(data) != 4:
                raise ValueError("unexpected standard MIPS instruction size")
            words.append(data if mode == 0 else data[::-1])
    return b"".join(words), len(words)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=1000)
    p.add_argument("--samples", type=int, default=5)
    a = p.parse_args()
    if min(a.rounds, a.samples) < 1:
        p.error("positive rounds and samples required")
    data, n = corpus()
    measure("mips32", 2, data, n, a.rounds, a.samples, mode_bits=4)
