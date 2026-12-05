#!/usr/bin/env python3
"""Compare stable runtime options and C callbacks against the tagged library."""
import argparse
import difflib
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"
p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--reference", type=Path, default=WORK / "reference")
args = p.parse_args()
out = WORK / "runtime"
out.mkdir(exist_ok=True)
for client in ("runtime_options", "allocator_lifecycle"):
    binaries = []
    for engine, lib in (("reference", args.reference), ("rust", WORK / "rust/release")):
        exe = out / (client + "-" + engine)
        subprocess.run(
            [
                os.getenv("CC", "cc"),
                "-std=c11",
                "-I",
                ROOT / "capstone-ffi/include",
                ROOT / "capstone-ffi/tests" / (client + ".c"),
                lib / "libcapstone.a",
                *([] if sys.platform == "darwin" else ["-ldl", "-lm", "-lpthread"]),
                "-o",
                exe,
            ],
            check=True,
        )
        binaries.append(exe)
    mask = subprocess.check_output([binaries[1], "supported"], text=True).strip()
    traces = [subprocess.check_output([exe, mask], text=True) for exe in binaries]
    for result, engine in zip(traces, ("reference", "rust")):
        (out / f"{client}-{engine}.txt").write_text(result)
    if traces[0] != traces[1]:
        print(
            "".join(
                difflib.unified_diff(*(s.splitlines(keepends=True) for s in traces))
            )[:10000]
        )
        raise SystemExit(f"{client}: mismatch")
    print(f"{client}: {len(traces[0].splitlines())} matching observations")
