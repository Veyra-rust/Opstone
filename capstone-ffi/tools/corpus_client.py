#!/usr/bin/env python3
"""Compare named fields from the same C client linked against two libraries."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"


def compare(architecture, field_names):
    OUT = WORK / architecture
    OUT.mkdir(parents=True, exist_ok=True)
    engines = {"reference": WORK / "reference", "rust": WORK / "rust/release"}
    for engine, directory in engines.items():
        binary = OUT / engine
        subprocess.run(
            [
                os.environ.get("CC", "cc"),
                "-std=c11",
                "-O2",
                "-I",
                WORK / "upstream/include",
                ROOT / f"capstone-ffi/tests/{architecture}_corpus.c",
                directory / "libcapstone.a",
                *([] if sys.platform == "darwin" else ["-ldl", "-lm", "-lpthread"]),
                "-o",
                binary,
            ],
            check=True,
        )
        with (OUT / (engine + ".txt")).open("w") as out:
            subprocess.run([binary], stdout=out, check=True)

    counts, fields = Counter(), Counter()
    with (OUT / "reference.txt").open() as ref, (OUT / "rust.txt").open() as rust, (
        OUT / "mismatches.jsonl"
    ).open("w") as errors:
        for left, right in zip(ref, rust, strict=True):
            key, *want = left.rstrip("\n").split("|")
            key2, *got = right.rstrip("\n").split("|")
            if key != key2:
                raise RuntimeError(f"case order differs: {key}, {key2}")
            counts["requests"] += 1
            labels = ("setup", "error") if key.endswith(",open") else field_names
            counts["reference_" + want[0]] += 1
            if want == got:
                counts["exact"] += 1
                continue
            names = (
                ["status"]
                if want[0] != got[0]
                else [f for f, a, b in zip(labels, want, got, strict=True) if a != b]
            )
            fields.update(names)
            print(
                json.dumps(dict(case=key, fields=names, reference=want, rust=got)),
                file=errors,
            )
    report = json.dumps(dict(counts=counts, mismatches=fields), indent=2)
    (OUT / "summary.json").write_text(report + "\n")
    print(report)
    return counts["exact"] == counts["requests"]
