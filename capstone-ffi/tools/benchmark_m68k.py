#!/usr/bin/env python3
"""Measure the full unmodified stable M68K application-facing example and all primary recipe families."""
import argparse
import re
import os
import sys
from iterator_benchmark import measure, WORK
from check_m68k import streams


def corpus():
    ref = WORK / "reference"
    os.environ["LIBCAPSTONE_PATH"] = str(ref)
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    import capstone as cs
    from pathlib import Path

    assert Path(cs._cs._name).resolve().parent == ref.resolve()
    handle = cs.Cs(8, 32 | 0x80000000)
    handle.detail = True
    words = re.findall(
        r"\{ (d\w+), (0x\w+), (0x\w+) \}",
        (WORK / "upstream/arch/M68K/M68KInstructionTable.inc").read_text(),
    )
    witnessed = set()
    encodings = [next(streams())]
    for word, (name, _, expected) in enumerate(words):
        if name in witnessed:
            continue
        data = (
            word.to_bytes(2, "big")
            + int(expected, 0).to_bytes(2, "big")
            + bytes.fromhex("800012349a452309de675645") * 2
        )
        i = next(handle.disasm(data, 0x1000, count=1), None)
        if i is not None and i.id:
            witnessed.add(name)
            encodings.append(bytes(i.bytes))
    data = b"".join(encodings)
    ins = list(handle.disasm(data, 0x1000))
    assert sum(i.size for i in ins) == len(data)
    return data, len(ins)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=2000)
    p.add_argument("--samples", type=int, default=5)
    args = p.parse_args()
    data, n = corpus()
    measure("m68k", 8, data, n, args.rounds, args.samples, mode_bits=32 | 0x80000000)
