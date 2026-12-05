#!/usr/bin/env python3
"""Measure native phases and the two full-detail C iterators on the same verified functions."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"


def records(directory):
    os.environ["LIBCAPSTONE_PATH"] = str(directory)
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    import capstone as cs

    assert Path(cs._cs._name).resolve().parent == directory.resolve()
    engine = cs.Cs(cs.CS_ARCH_WASM, 0)
    engine.detail = True
    for code in BODIES:
        consumed = 0
        for i in engine.disasm(code, 0x1000):
            raw = i._raw
            d = raw.detail.contents
            # A valid opcode has ID zero. Read its detail through the public C
            # record, since the binding's convenience property reserves zero.
            w = d.arch.wasm
            ops = []
            for op in w.operands[: w.op_count]:
                if op.type == cs.wasm_const.WASM_OP_BRTABLE:
                    val = (
                        op.brtable.length,
                        op.brtable.address,
                        op.brtable.default_target,
                    )
                else:
                    val = getattr(
                        op,
                        {
                            2: "int7",
                            3: "varuint32",
                            4: "varuint64",
                            5: "uint32",
                            6: "uint64",
                        }[op.type],
                    )
                ops.append([op.type, op.size, val])
            print(
                json.dumps(
                    [
                        i.address,
                        i.id,
                        i.size,
                        i.mnemonic,
                        i.op_str,
                        list(i.bytes),
                        list(d.groups[: d.groups_count]),
                        ops,
                    ]
                )
            )
            consumed += i.size
        if consumed != len(code):
            raise ValueError("incomplete compiler stream")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--records", type=Path)
    p.add_argument("--rounds", type=int, default=6000)
    p.add_argument("--samples", type=int, default=5)
    a = p.parse_args()
    if a.records:
        records(a.records)
        return
    if a.rounds < 1 or a.samples < 1:
        p.error("rounds and samples must be positive")
    results = []
    out = WORK / "wasm"
    out.mkdir(parents=True, exist_ok=True)
    for label, directory in (
        ("reference", WORK / "reference"),
        ("rust", WORK / "rust/release"),
    ):
        snapshot = subprocess.check_output(
            [sys.executable, __file__, "--records", directory]
        )
        (out / (label + "-compiler.jsonl")).write_bytes(snapshot)
        results.append(snapshot)
    if results[0] != results[1]:
        raise ValueError("different verified compiler records")
    from iterator_benchmark import measure

    measure(
        "wasm", 13, b"".join(BODIES), len(results[0].splitlines()), a.rounds, a.samples
    )


BODIES = [
    bytes.fromhex(s)
    for s in (ROOT / "tests/reference/modes/wasm.hex").read_text().splitlines()
]
if __name__ == "__main__":
    main()
