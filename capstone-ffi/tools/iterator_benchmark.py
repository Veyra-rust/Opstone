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


def witness_corpus(arch, mode_bits, case_mode, id_count, cases, prefix):
    # Use the reference as the sole selector of one example for each public ID.
    directory = WORK / "reference"
    os.environ["LIBCAPSTONE_PATH"] = str(directory)
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    import capstone as cs

    assert Path(cs._cs._name).resolve().parent == directory.resolve()
    handle = cs.Cs(arch, mode_bits)
    handle.detail = True
    witnesses = {}
    for _, mode, flags, data, _ in cases():
        if mode != case_mode or flags:
            continue
        record = next(handle.disasm(data, 0x1000, count=1), None)
        if record is not None:
            witnesses.setdefault(record.id, bytes(record.bytes))
        if len(witnesses) == id_count:
            break
    if len(witnesses) != id_count:
        raise ValueError("missing instruction IDs")
    data = prefix + b"".join(witnesses[key] for key in sorted(witnesses))
    decoded = list(handle.disasm(data, 0x1000))
    if sum(i.size for i in decoded) != len(data):
        raise ValueError("incomplete benchmark stream")
    return data, len(decoded)
