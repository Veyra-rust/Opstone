#!/usr/bin/env python3
"""Time native decode, formatting and full-detail C iteration on a verified instruction stream."""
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


def measure(mode, arch_id, corpus, count, rounds, samples_per_engine, mode_bits=0):
    out = WORK / mode
    out.mkdir(exist_ok=True, parents=True)
    binary = out / "corpus.bin"
    binary.write_bytes(corpus)
    rate = {}
    samples = {}
    checksums = set()
    for engine, lib in (
        ("reference", WORK / "reference"),
        ("rust", WORK / "rust/release"),
    ):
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
                subprocess.check_output(
                    [exe, str(arch_id), str(rounds), str(mode_bits)], input=corpus
                )
            )
            for _ in range(samples_per_engine + 1)
        ][1:]
        checksums.update(x["checksum"] for x in samples[engine])
    if len(checksums) != 1:
        raise ValueError("C iterator checksums differ")
    samples["native"] = [
        json.loads(
            subprocess.check_output(
                [
                    ROOT / "target/release/examples/probe",
                    "bench",
                    mode,
                    binary,
                    str(rounds),
                ]
            )
        )
        for _ in range(samples_per_engine + 1)
    ][1:]
    for engine, data in samples.items():
        assert all(x["iterations"] == count * rounds for x in data)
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
        rounds=rounds,
        median=rate,
        samples=samples,
    )
    (out / "benchmark.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "samples"}, indent=2))
