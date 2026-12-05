#!/usr/bin/env python3
"""Measure a mixed-length stream with one reference-selected witness per emitted public ID."""
import argparse
import re
from check_systemz import WORK, cases, reachable_ids
from iterator_benchmark import measure, witness_corpus

if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=100)
    p.add_argument("--samples", type=int, default=5)
    a = p.parse_args()
    if min(a.rounds, a.samples) < 1:
        p.error("positive counts required")
    source = (WORK / "upstream/tests/test_systemz.c").read_text()
    prefix = bytes.fromhex(
        re.search(r'#define SYSZ_CODE "(.*?)"', source)[1].replace(r"\x", "")
    )
    data, count = witness_corpus(6, 0, 0, len(reachable_ids()), cases, prefix)
    measure("systemz", 6, data, count, a.rounds, a.samples)
