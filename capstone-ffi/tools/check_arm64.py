#!/usr/bin/env python3
"""Compare pinned stable ARM64 public records over table leaves, alias neighborhoods and held-out words."""
import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import random
import subprocess
import sys
from mips_selectors import leaf_inputs
from stream_corpus import ROOT, WORK

FIELDS = (
    "id",
    "size",
    "pc",
    "mnemonic",
    "op_str",
    "bytes",
    "groups",
    "implicit_reads",
    "implicit_writes",
    "access_status",
    "reads",
    "writes",
    "cc",
    "flags",
    "generic_writeback",
    "arm64_writeback",
    "postindex",
    "op_count",
    "operands",
)
PART = ("value", "lane", "vas", "shift", "shift_value", "ext", "access")


def random_words(seed, count):
    rng = random.Random(seed)
    for n in range(count):
        yield "fresh_random", n % 4, 32 * ((n >> 2) & 1), rng.getrandbits(32)


def cases(quick=False):
    leaves = leaf_inputs(
        WORK / "upstream/arch/AArch64/AArch64GenDisassemblerTables.inc", 3
    )
    for name, words in leaves.items():
        for w in words:
            yield "selector", 0, 0, w
            if not quick:
                yield "big_unsigned", 3, 32, w
    r = random.Random(0x504152495459)
    for n in range(8000 if quick else 65536):
        yield "held_out", n % 4, 32 * ((n >> 2) & 1), r.getrandbits(32)
    for w in (
        0xD503201F,
        0xB3407C1F,
        0x93407C3F,
        0xD348FC20,
        0x4E040C20,
        0xD5033F9F,
        0xD5087800,
        0xD53BD040,
        0xF9800000,
        0x44A09C00,
        0x25A01400,
        0xC00800FF,
        0xE0200000,
        0x4CDF7000,
        0xA9BF7BFD,
        0x4C40A001,
        0x04102820,
    ):
        for v in (0, 31, 1 << 31, 31 << 5, 7 << 10, 3 << 22, 0xFFFF):
            for m in range(2 if quick else 4):
                yield "aliases", m, 32 * (m % 2), w ^ v

    if not quick:
        # Enumerate every N:immr:imms combination for the scalar and SVE mask shapes.
        for base in (
            0x05000000,
            0x05400000,
            0x05800000,
            0x05C00000,
            0xB20003E0,
            0x320003E0,
            0x92000020,
            0x12000020,
        ):
            for imm in range(8192):
                mode = imm % 4
                yield "logical_masks", mode, 32 * ((imm >> 2) & 1), base | (
                    imm << (5 if base >> 24 == 5 else 10)
                )
        for key in range(16384):
            for rt in (31, key % 31):
                yield "system", key % 4, 32 * ((key >> 2) & 1), 0xD5080000 | (
                    key << 5
                ) | rt
        for base in (0xD5000000, 0xD5200000):
            for key in range(65536):
                yield "system_registers", key % 4, 32 * ((key >> 2) & 1), base | (
                    key << 5
                ) | (key % 32)
        hold = random.Random(0x48324E4557)
        for n in range(131072):
            yield "validation", n % 4, 32 * ((n >> 2) & 1), hold.getrandbits(32)


def compare(args, items=None):
    args.output.mkdir(parents=True, exist_ok=True)
    binaries = []
    for engine, lib in (("reference", args.reference), ("rust", args.rust)):
        executable = args.output / engine
        subprocess.run(
            [
                os.getenv("CC", "cc"),
                "-O2",
                "-std=c11",
                "-I",
                WORK / "upstream/include",
                ROOT / "capstone-ffi/tests/arm64_corpus.c",
                lib / "libcapstone.a",
                *([] if sys.platform == "darwin" else ["-ldl", "-lm", "-lpthread"]),
                "-o",
                executable,
            ],
            check=True,
        )
        binaries.append(executable)
    if items is None:
        items = list(
            cases(args.quick) if args.seed is None else random_words(args.seed, args.count)
        )
    wire = b"".join(
        bytes([m, flags | ((idx >> 3) & 1), 4, m >> 1])
        + w.to_bytes(4, "big" if m % 2 else "little")
        + bytes(28)
        for idx, (_, m, flags, w) in enumerate(items)
    )
    outputs = []
    for p in binaries:
        dst = p.with_suffix(".txt")
        with dst.open("wb") as out:
            subprocess.run([p], input=wire, stdout=out, check=True)
        outputs.append(dst)
    results = defaultdict(Counter)
    totals = Counter()
    families = Counter()
    with outputs[0].open() as ref, outputs[1].open() as rust, (
        args.output / "mismatches.jsonl"
    ).open("w") as log:
        for (k, m, fl, w), left, right in zip(items, ref, rust, strict=True):
            c = results[k]
            c["cases"] += 1
            ws, bs = left.rstrip().rsplit("#", 1)
            gs, br = right.rstrip().rsplit("#", 1)
            c["accepted"] += bool(ws)
            c["rust_accepted"] += bool(gs)
            if ws == gs and bs == br:
                c["exact"] += 1
                continue
            wa = ws.split("|") if ws else []
            ga = gs.split("|") if gs else []
            fields = []
            if not wa or not ga:
                fields += ["false_accept" if ga else "false_reject"]
            else:
                for f, a, b in zip(FIELDS, wa, ga, strict=True):
                    if a == b:
                        continue
                    if f != "operands":
                        fields.append(f)
                        continue
                    for l, r in zip(a.split("/"), b.split("/")):
                        if not l or not r:
                            continue
                        la = l.split(":")
                        ra = r.split(":")
                        if la[0] != ra[0]:
                            fields.append("op.type")
                        for part, x, y in zip(PART, la[1:], ra[1:], strict=True):
                            if x != y:
                                fields.append("op." + part)
            if bs != br:
                fields.append("boundaries")
            totals.update(set(fields))
            ff = (wa or ga)[3]
            families[ff] += 1
            print(
                json.dumps(
                    dict(
                        k=k,
                        m=m,
                        flags=fl,
                        w=f"{w:08x}",
                        fields=sorted(set(fields)),
                        ref=wa,
                        rust=ga,
                    )
                ),
                file=log,
            )
    summary = dict(counts=results, fields=totals, families=dict(families.most_common()))
    (args.output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(
        json.dumps(
            {"counts": results, "fields": totals, "top": families.most_common(20)}
        )
    )
    return not totals


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--rust", type=Path, default=WORK / "rust/release")
    p.add_argument("--output", type=Path, default=WORK / "arm64-expanded")
    p.add_argument("--quick", action="store_true")
    p.add_argument(
        "--seed",
        type=lambda v: int(v, 0),
        help="run only a fresh fixed-seed word corpus",
    )
    p.add_argument("--count", type=int, default=65536)
    a = p.parse_args()
    raise SystemExit(0 if compare(a) else 1)
