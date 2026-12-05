#!/usr/bin/env python3
"""Measure a balanced all-ID tms320c64x workload and the original client instruction stream."""
import argparse
from check_tms320c64x import cases, client_bytes
from iterator_benchmark import measure, witness_corpus


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=3000)
    p.add_argument("--samples", type=int, default=5)
    a = p.parse_args()
    if min(a.rounds, a.samples) < 1:
        p.error("positive rounds and samples required")
    data, count = witness_corpus(9, 2147483648, 1, 144, cases, client_bytes())
    measure("tms320c64x", 9, data, count, a.rounds, a.samples, mode_bits=2147483648)
