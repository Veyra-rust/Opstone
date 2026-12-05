#!/usr/bin/env python3
"""Compare the pinned release's full stable mode, option and public name inventory."""
import argparse
from collections import Counter
from itertools import zip_longest
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"


def modes():
    # The release header defines bits 0 through 10 and bit 31. Every subset is
    # tested, then every individual reserved bit and several mixed controls.
    bits = [0, 1 << 31]
    values = {endian | lo for endian in bits for lo in range(1 << 11)}
    values.update(1 << bit for bit in range(11, 31))
    values.update((0xFFFFFFFF, 0xAAAAAAAA, 0x55555555))
    for arch in range(18):
        for m in sorted(values):
            yield arch, m
    for arch in (18, 19, 65535):
        yield arch, 0


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--clients", nargs=2, type=Path, metavar=("REFERENCE", "RUST"),
                   help="run the prelinked client beside each target's shared library")
    p.add_argument("--output", type=Path, default=WORK / "public-inventory")
    args = p.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    totals = Counter()
    diffs = Counter()
    accepted = []
    arch_counts = {}
    with tempfile.TemporaryDirectory() as td, (args.output / "mismatches.jsonl").open(
        "w"
    ) as log:
        t = Path(td)
        if args.clients:
            bins = [path.resolve() for path in args.clients]
        else:
            bins = []
            for name, lib in (
                ("reference", args.reference),
                ("rust", WORK / "rust/release"),
            ):
                exe = t / name
                subprocess.run(
                    [
                        os.getenv("CC", "cc"),
                        "-std=c11",
                        "-O2",
                        "-I",
                        WORK / "upstream/include",
                        ROOT / "capstone-ffi/tests/inventory.c",
                        lib / "libcapstone.a",
                        *([] if sys.platform == "darwin" else ["-lm", "-ldl", "-lpthread"]),
                        "-o",
                        exe,
                    ],
                    check=True,
                )
                bins.append(exe)
        subprocess.run([bins[1], "invalid-tricore"], check=True)
        for section in ("defaults", "modes", "options", "names"):
            request = t / "requests"
            request.write_text(
                "".join(
                    f"{a} {m:x}\n"
                    for a, m in (modes() if section == "modes" else accepted)
                )
            )
            with request.open("rb") as inf1, request.open("rb") as inf2:
                procs = [
                    subprocess.Popen([exe, section], stdin=f, stdout=subprocess.PIPE)
                    for exe, f in zip(bins, (inf1, inf2))
                ]
                for a, b in zip_longest(*(proc.stdout for proc in procs)):
                    if a is None or b is None:
                        raise RuntimeError(f"{section}: probes lost synchronization")
                    k, ref = a.rstrip(b"\r\n").split(b"\t", 1)
                    k2, got = b.rstrip(b"\r\n").split(b"\t", 1)
                    if k != k2:
                        raise RuntimeError(
                            f"{section}: different probe keys {k!r} and {k2!r}"
                        )
                    tokens = k.split()
                    kind = tokens[0].decode()
                    key = section + "." + kind
                    totals[key] += 1
                    if ref != got:
                        diffs[key] += 1
                        if diffs[key] <= 30:
                            print(
                                json.dumps(
                                    dict(
                                        key=k.decode(),
                                        reference=ref.decode(),
                                        rust=got.decode(),
                                    )
                                ),
                                file=log,
                            )
                    if kind == "open" and ref == b"0 1" and got == ref:
                        aidx = int(tokens[1])
                        accepted.append((aidx, int(tokens[2], 16)))
                        arch_counts[str(aidx)] = arch_counts.get(str(aidx), 0) + 1
                for proc in procs:
                    if proc.wait():
                        raise RuntimeError(f"{section}: probe failed")
    if len(accepted) != 1777 or totals["names.name"] != 898825:
        raise RuntimeError("incomplete architecture, mode or name inventory")
    summary = dict(observations=totals, differences=diffs, accepted_modes=arch_counts)
    text = json.dumps(summary, indent=2)
    (args.output / "summary.json").write_text(text + "\n")
    print(text)
    return int(bool(diffs))


if __name__ == "__main__":
    raise SystemExit(main())
