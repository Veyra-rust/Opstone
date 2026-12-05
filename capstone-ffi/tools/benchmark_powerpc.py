#!/usr/bin/env python3
"""Benchmark the official big-endian PowerPC integer, float, vector and system corpus."""
import argparse
from check_powerpc import official
from iterator_benchmark import measure

if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--rounds", type=int, default=1500)
    ap.add_argument("--samples", type=int, default=5)
    a = ap.parse_args()
    if min(a.rounds, a.samples) < 1:
        ap.error("positive rounds and samples required")
    words = [data for _, _, _, data, _ in official()]
    measure(
        "powerpc",
        4,
        b"".join(words),
        len(words),
        a.rounds,
        a.samples,
        mode_bits=(1 << 31) | 8,
    )
