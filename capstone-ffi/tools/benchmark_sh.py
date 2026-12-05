#!/usr/bin/env python3
"""Release SH4A/FPU timings on scalar, branch, transfer and FPU instructions."""
import argparse
import os
from pathlib import Path
import sys
from check_sh import WORK
from iterator_benchmark import measure


def corpus():
    ref = WORK / "reference"
    os.environ["LIBCAPSTONE_PATH"] = str(ref)
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    import capstone as cs

    assert Path(cs._cs._name).resolve().parent == ref.resolve()
    h = cs.Cs(cs.CS_ARCH_SH, cs.CS_MODE_SH4A | cs.CS_MODE_SHFPU)
    chosen = {}
    for word in range(65536):
        data = word.to_bytes(2, "little")
        insn = next(h.disasm(data, 0x1000, 1), None)
        if insn:
            chosen.setdefault((insn.id, insn.mnemonic), data)
    return b"".join(chosen[k] for k in sorted(chosen)), len(chosen)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=2000)
    p.add_argument("--samples", type=int, default=5)
    args = p.parse_args()
    if min(args.rounds, args.samples) < 1:
        p.error("positive samples and rounds required")
    data, count = corpus()
    measure("sh", 16, data, count, args.rounds, args.samples, 32 | 64)
