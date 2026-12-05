#!/usr/bin/env python3
"""Benchmark the native HD6309 backend and both stable C iterators."""
import argparse
import os
from pathlib import Path
import sys

from check_m680x import WORK, client_bytes
from iterator_benchmark import measure


def corpus():
    path = WORK / "reference"
    os.environ["LIBCAPSTONE_PATH"] = str(path)
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    import capstone as cs

    assert Path(cs._cs._name).resolve().parent == path.resolve()
    h = cs.Cs(cs.CS_ARCH_M680X, cs.CS_MODE_M680X_6309)
    rows = {}
    for prefix in (b"", b"\x10", b"\x11"):
        for op in range(256):
            data = prefix + bytes([op, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18])
            i = next(h.disasm(data, 0x1000, 1))
            if i.mnemonic != "fcb":
                rows.setdefault(i.id, bytes(i.bytes))
    data = client_bytes()[1] + b"".join(rows[k] for k in sorted(rows))
    insns = list(h.disasm(data, 0x1000))
    assert sum(i.size for i in insns) == len(data)
    return data, len(insns)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=2000)
    p.add_argument("--samples", type=int, default=5)
    a = p.parse_args()
    if min(a.rounds, a.samples) < 1:
        p.error("positive rounds and samples required")
    data, count = corpus()
    measure("m680x", 10, data, count, a.rounds, a.samples, 4)
