#!/usr/bin/env python3
"""Compare custom ARM64 formatter arguments, capacities, and rewritten output."""
import argparse
from collections import Counter
import json
import os
import re
from pathlib import Path
import struct
import subprocess
import sys

from check_arm64 import cases, random_words
from stream_corpus import ROOT, WORK


def fixtures():
    for path in sorted((WORK / "upstream/suite/MC/AArch64").glob("*.cs")):
        lines = path.read_text().splitlines()
        for row, line in enumerate(lines[1:]):
            if not line.strip() or line.lstrip().startswith(("#", "//")):
                continue
            data = bytes(
                int(v, 16) for v in re.split(r"[,\s]+", line.split("=")[0].strip())
            )
            assert len(data) == 4
            yield "fixtures", row % 2, int.from_bytes(data, "little")


def words(quick):
    yield from fixtures()
    for label, m, _, w in cases(quick=quick):
        yield label, m, w


def main(args):
    args.output.mkdir(exist_ok=True, parents=True)
    inp = args.output / "queries"
    items = (
        list(words(args.quick))
        if args.seed is None
        else [(k, m, w) for k, m, _, w in random_words(args.seed, args.count)]
    )
    flags = (0, 7, 16, 25)
    with inp.open("wb") as f:
        for _, m, w in items:
            data = w.to_bytes(4, "big" if m & 1 else "little")
            for opt in flags:
                f.write(struct.pack("<4BI32s", 1, opt, 4, 0, (m & 1) << 31, data))
    outputs = []
    for name, lib in [("reference", args.reference), ("rust", args.rust)]:
        exe = args.output / name
        subprocess.run(
            [
                os.environ.get("CC", "cc"),
                "-O2",
                "-std=c11",
                *(["-DTRACE_ALLOCATIONS"] if args.allocations else []),
                "-I",
                WORK / "upstream/include",
                ROOT / "capstone-ffi/tests/arm64_printer_hooks.c",
                lib / "libcapstone.a",
                *([] if sys.platform == "darwin" else ["-lpthread", "-lm", "-ldl"]),
                "-o",
                exe,
            ],
            check=True,
        )
        dest = exe.with_suffix(".txt")
        with inp.open("rb") as f, dest.open("wb") as d:
            subprocess.run([exe], stdin=f, stdout=d, check=True)
        outputs.append(dest)
    cnt = Counter()
    families = Counter()
    with outputs[0].open() as a, outputs[1].open() as b, (
        args.output / "mismatches.jsonl"
    ).open("w") as log:
        for kind, m, w in items:
            for opt in flags:
                ref, got = a.readline().rstrip("\n"), b.readline().rstrip("\n")
                if not ref or not got:
                    raise ValueError("short reply")
                cnt["cases"] += 1
                rf, rv, rs = ref.split(" ", 2)
                gf, gv, gs = got.split(" ", 2)
                if args.allocations:
                    reference_calls, alloc_calls = rf.split(":")
                    cnt["allocator_calls"] += int(alloc_calls)
                else:
                    reference_calls = rf
                cnt["callbacks"] += int(reference_calls)
                cnt["accepted"] += bool(rs)
                if ref == got:
                    cnt["exact"] += 1
                    continue
                dif = [
                    k
                    for k, l, r in [
                        ("calls", rf, gf),
                        ("trace", rv, gv),
                        ("text", rs, gs),
                    ]
                    if l != r
                ]
                cnt.update(dif)
                families[rs.split("|")[2] if rs else "invalid"] += 1
                print(
                    json.dumps(
                        dict(
                            kind=kind,
                            mode=m,
                            word=f"{w:08x}",
                            opt=opt,
                            fields=dif,
                            ref=ref,
                            got=got,
                        )
                    ),
                    file=log,
                )
        if a.readline() or b.readline():
            raise ValueError("extra reply")
    report = dict(counts=cnt, families=dict(families.most_common()))
    (args.output / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    print(dict(cnt), families.most_common(12))
    return cnt["cases"] == cnt["exact"]


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--allocations", action="store_true", help="compare allocator calls interleaved with printf callbacks")
    p.add_argument("--quick", action="store_true")
    p.add_argument("--seed", type=lambda s: int(s, 0))
    p.add_argument("--count", type=int, default=65536)
    p.add_argument("--rust", type=Path, default=WORK / "rust/release")
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "arm64-callbacks")
    a = p.parse_args()
    raise SystemExit(0 if main(a) else 1)
