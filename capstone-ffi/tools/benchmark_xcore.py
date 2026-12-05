#!/usr/bin/env python3
"""Measure a balanced all-ID XCore workload and the original client instruction stream."""
import argparse
import os
from pathlib import Path
import sys
from check_xcore import WORK, cases, client_bytes
from iterator_benchmark import measure


def corpus():
    # Use the reference as the sole selector of one example for each public ID.
    directory = WORK / "reference"
    os.environ["LIBCAPSTONE_PATH"] = str(directory)
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    import capstone as cs
    from capstone.xcore_const import XCORE_INS_ENDING

    assert Path(cs._cs._name).resolve().parent == directory.resolve()
    handle = cs.Cs(cs.CS_ARCH_XCORE, 0)
    witnesses = {}
    for _, mode, flags, data, _ in cases():
        if mode or flags:
            continue
        record = next(handle.disasm(data, 0x1000, count=1), None)
        if record is not None:
            witnesses.setdefault(record.id, bytes(record.bytes))
        if len(witnesses) == XCORE_INS_ENDING - 1:
            break
    if len(witnesses) != XCORE_INS_ENDING - 1:
        raise ValueError("missing instruction IDs")
    data = client_bytes() + b"".join(witnesses[key] for key in sorted(witnesses))
    decoded = list(handle.disasm(data, 0x1000))
    if sum(i.size for i in decoded) != len(data):
        raise ValueError("incomplete XCore benchmark stream")
    return data, len(decoded)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=3000)
    p.add_argument("--samples", type=int, default=5)
    a = p.parse_args()
    if min(a.rounds, a.samples) < 1:
        p.error("positive rounds and samples required")
    data, count = corpus()
    measure("xcore", 7, data, count, a.rounds, a.samples)
