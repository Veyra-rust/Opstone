#!/usr/bin/env python3
"""Compare variadic callback boundaries, arguments, capacity, text and PowerPC alias detail."""
import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

from check_powerpc import official
from check_tms320c64x import client_bytes
from mips_selectors import leaf_inputs
from stream_corpus import ROOT, WORK


def inputs():
    root = WORK / "upstream/arch"
    systemz = root / "SystemZ/SystemZGenDisassemblerTables.inc"
    for width, words in leaf_inputs(systemz).items():
        for word in sorted(words):
            yield 0, 0, (word & ((1 << int(width)) - 1)).to_bytes(
                int(width) // 8, "big"
            )
    yield 0, 0, bytes.fromhex("c0f4bffff800")  # target equals 32-bit C LONG_MIN
    for p in sorted((WORK / "upstream/suite/MC/SystemZ").glob("*.cs")):
        for line in p.read_text().splitlines():
            if line.startswith("0x"):
                yield 0, 0, bytes(int(v, 16) for v in line.split(" = ")[0].split(","))
    tms = root / "TMS320C64x/TMS320C64xGenDisassemblerTables.inc"
    for word in sorted(leaf_inputs(tms)["32"]):
        for mask in (0, 0x1FE00, 0x03FE0000, 0x70001003, 0xB0001002):
            yield 1, 0, (word ^ mask).to_bytes(4, "big")
    sample = client_bytes()
    for offset in range(0, len(sample), 4):
        yield 1, 0, sample[offset : offset + 4]
    ppc = root / "PowerPC/PPCGenDisassemblerTables.inc"
    for table, words in leaf_inputs(ppc, 3).items():
        if table not in ("32", "QPX32", "PS32"):
            continue
        features = {"32": 0, "QPX32": 2, "PS32": 4}[table]
        for word in sorted(words):
            for syntax in (0, 1):
                yield 2, features | syntax, word.to_bytes(4, "big")
    for _, _, flags, data, _ in official():
        yield 2, int(bool(flags & 16)), data
    for bo in range(32):
        for bi in range(32):
            for control in (0, 0x7FFD, 0x8002, 0xFFFB):
                yield 2, bi & 1, (0x40000000 | bo << 21 | bi << 16 | control).to_bytes(
                    4, "big"
                )
    rng = random.Random(0xC05F509)
    for arch in range(3):
        for _ in range(16384):
            width = (6, 4, 4)[arch]
            yield arch, 0, rng.getrandbits(width * 8).to_bytes(width, "big")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "dsp-controls")
    args = p.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    counts = defaultdict(Counter)
    mismatches = []
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        rows = list(dict.fromkeys(inputs()))
        data = work / "input"
        with data.open("wb") as f:
            for arch, variant, word in rows:
                for detail in (True, False):
                    for mutated in (False, True):
                        f.write(
                            bytes(
                                (
                                    arch if detail else arch + 3,
                                    mutated,
                                    len(word),
                                    variant,
                                )
                            )
                        )
                        f.write(word.ljust(32, b"\0"))
        runs = []
        for label, lib in (
            ("reference", args.reference),
            ("rust", WORK / "rust/release"),
        ):
            binary = work / label
            subprocess.run(
                [
                    os.getenv("CC", "cc"),
                    "-std=c11",
                    "-O2",
                    "-I",
                    WORK / "upstream/include",
                    ROOT / "capstone-ffi/tests/dsp_callbacks.c",
                    lib / "libcapstone.a",
                    *([] if sys.platform == "darwin" else ["-lm", "-lpthread", "-ldl"]),
                    "-o",
                    binary,
                ],
                check=True,
            )
            with data.open("rb") as source:
                runs.append(
                    subprocess.Popen(
                        [binary, "batch"], stdin=source, stdout=subprocess.PIPE
                    )
                )
        for arch, variant, word in rows:
            c = counts[["systemz", "tms320c64x", "powerpc"][arch]]
            for detail in (True, False):
                for mutated in (False, True):
                    a, b = (run.stdout.readline() for run in runs)
                    if not a or not b:
                        raise RuntimeError("client stopped early")
                    c["requests"] += 1
                    c["callback_calls"] += int(a.rsplit(b"#", 1)[1].split(b",")[0])
                    c["accepted"] += b"@" in a
                    c["exact"] += a == b
                    if a != b and sum(m["arch"] == arch for m in mismatches) < 100:
                        mismatches.append(
                            dict(
                                arch=arch,
                                variant=variant,
                                word=word.hex(),
                                detail=detail,
                                mutated=mutated,
                                expected=a.decode(errors="replace").strip(),
                                actual=b.decode(errors="replace").strip(),
                            )
                        )
        for run in runs:
            assert not run.stdout.read() and run.wait() == 0
    (args.output / "summary.json").write_text(json.dumps(counts, indent=2) + "\n")
    (args.output / "mismatches.json").write_text(
        json.dumps(mismatches, indent=2) + "\n"
    )
    print(json.dumps(counts, indent=2))
    if mismatches:
        print(json.dumps(mismatches[:5],indent=2))
    return bool(mismatches)


if __name__ == "__main__":
    sys.exit(main())
