#!/usr/bin/env python3
"""Balance each observed SPARC public ID with one reference-selected witness."""
import argparse
import os
from pathlib import Path
import sys
from check_sparc import WORK, cases
from iterator_benchmark import measure


def corpus():
    libdir = WORK / "reference"
    os.environ["LIBCAPSTONE_PATH"] = str(libdir)
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    import capstone as cs
    from capstone.sparc_const import SPARC_INS_ENDING

    assert Path(cs._cs._name).resolve().parent == libdir.resolve()
    handle = cs.Cs(cs.CS_ARCH_SPARC, 0)
    words = {}
    for _, mode, flags, data, _ in cases():
        if len(data) != 4:
            continue
        i = next(handle.disasm(data, 0x1000, 1), None)
        if i is not None:
            words.setdefault(i.id, bytes(i.bytes))
        if len(words) == SPARC_INS_ENDING - 1:
            break
    if len(words) != SPARC_INS_ENDING - 1:
        raise ValueError("missing SPARC instruction IDs")
    return b"".join(words[i] for i in sorted(words)), len(words)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=1500)
    p.add_argument("--samples", type=int, default=5)
    a = p.parse_args()
    if min(a.rounds, a.samples) < 1:
        p.error("positive rounds and samples required")
    data, n = corpus()
    measure("sparc", 5, data, n, a.rounds, a.samples)
