#!/usr/bin/env python3
"""Measure native phases and the two full-detail C iterators on the same verified functions."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import statistics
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
    out = WORK / "wasm"
    out.mkdir(exist_ok=True, parents=True)
    corpus = b"".join(BODIES)
    binary = out / "compiler.bin"
    binary.write_bytes(corpus)
    sizes = []
    rate = {}
    samples = {}
    checksums = set()
    for engine, lib in (
        ("reference", WORK / "reference"),
        ("rust", WORK / "rust/release"),
    ):
        snapshot = subprocess.check_output([sys.executable, __file__, "--records", lib])
        (out / (engine + "-compiler.jsonl")).write_bytes(snapshot)
        sizes.append(snapshot)
        exe = out / ("iter-" + engine)
        subprocess.run(
            [
                os.getenv("CC", "cc"),
                "-O3",
                "-std=c11",
                "-I",
                WORK / "upstream/include",
                ROOT / "capstone-ffi/tests/iterator_bench.c",
                lib / "libcapstone.a",
                *([] if sys.platform == "darwin" else ["-ldl", "-lm", "-lpthread"]),
                "-o",
                exe,
            ],
            check=True,
        )
        samples[engine] = [
            json.loads(
                subprocess.check_output([exe, "13", str(a.rounds)], input=corpus)
            )
            for _ in range(a.samples + 1)
        ][1:]
        checksums.update(x["checksum"] for x in samples[engine])
    if sizes[0] != sizes[1] or len(checksums) != 1:
        raise ValueError("different compiler records or checksums")
    count = len(sizes[0].splitlines())
    samples["native"] = [
        json.loads(
            subprocess.check_output(
                [
                    ROOT / "target/release/examples/probe",
                    "bench",
                    "wasm",
                    binary,
                    str(a.rounds),
                ]
            )
        )
        for _ in range(a.samples + 1)
    ][1:]
    for engine, data in samples.items():
        assert all(x["iterations"] == count * a.rounds for x in data)
        rate[engine] = {
            k.removesuffix("_seconds"): statistics.median(
                x["iterations"] / x[k] for x in data
            )
            for k in data[0]
            if k.endswith("_seconds")
        }
    report = dict(
        sha256=hashlib.sha256(corpus).hexdigest(),
        bytes=len(corpus),
        instructions=count,
        host=platform.platform(),
        rounds=a.rounds,
        median=rate,
        samples=samples,
    )
    (out / "benchmark.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "samples"}, indent=2))


BODIES = [
    bytes.fromhex(s)
    for s in (ROOT / "tests/reference/modes/wasm.hex").read_text().splitlines()
]
if __name__ == "__main__":
    main()
