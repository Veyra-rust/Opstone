#!/usr/bin/env python3
"""Compare A32 and Thumb2 Advanced SIMD structure encoding fields against pinned Capstone."""
import argparse
from collections import Counter
import itertools
import json
from pathlib import Path
import subprocess

from differential import ROOT, diff, handle, load_capstone, oracle_record


def cases():
    # Vary A, L, type, size/index_align, destination bank boundary, base and
    # all three forms of Rm. The opcode top byte differs in ARM/Thumb state.
    for thumb, single, load, kind, ia, d, rn, rm in itertools.product(
        range(2),
        range(2),
        range(2),
        range(16),
        range(16),
        (0, 1, 27, 29, 30, 31),
        (4, 15),
        (15, 13, 2),
    ):
        w = (
            (0xF9 if thumb else 0xF4) << 24
            | single << 23
            | (d >> 4) << 22
            | load << 21
            | rn << 16
            | (d & 15) << 12
            | kind << 8
            | ia << 4
            | rm
        )
        b = w.to_bytes(4, "little")
        yield ("thumb", b[2:] + b[:2]) if thumb else ("arm", b)


def compare_cases(description, cases, output_dir):
    p = argparse.ArgumentParser(description=description)
    p.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    p.add_argument("--build", type=Path, default=ROOT / "target/reference-modes")
    p.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/modes_probe"
    )
    p.add_argument("--output", type=Path, default=ROOT / "target" / output_dir)
    p.add_argument("--strict", action="store_true")
    args = p.parse_args()
    cs = load_capstone(args.reference, args.build)
    engines = {}
    args.output.mkdir(parents=True, exist_ok=True)
    counts = Counter()
    fields = Counter()
    rows = iter(cases())
    with (args.output / "mismatches.jsonl").open("w") as output:
        while batch := list(itertools.islice(rows, 4096)):
            req = "".join(f"one {m} 1000 {b.hex()}\n" for m, b in batch)
            got = subprocess.check_output(
                [args.probe], input=req, text=True
            ).splitlines()
            if len(got) != len(batch):
                raise SystemExit("probe result count mismatch")
            for (m, b), answer in zip(batch, map(json.loads, got)):
                if m not in engines:
                    mode, *settings = m.split("+")
                    engines[m] = handle(
                        cs, mode, ["CS_MODE_" + s.upper() for s in settings]
                    )
                i = next(engines[m].disasm(b, 0x1000, 1), None)
                want = oracle_record(cs, i, m) if i else {"error": "rejected"}
                delta = diff(want, answer)
                counts["total"] += 1
                counts["decoded"] += i is not None
                counts["exact"] += not delta
                if delta:
                    fields.update(delta)
                    print(
                        json.dumps(
                            dict(
                                mode=m,
                                bytes=b.hex(),
                                want=want,
                                got=answer,
                                fields=delta,
                            )
                        ),
                        file=output,
                    )
    print(dict(counts), dict(fields))
    (args.output / "summary.json").write_text(
        json.dumps(dict(counts=counts, fields=fields), indent=2) + "\n"
    )
    if args.strict and fields:
        raise SystemExit(1)


if __name__ == "__main__":
    compare_cases(__doc__, cases, "arm-simd-memory-coverage")
