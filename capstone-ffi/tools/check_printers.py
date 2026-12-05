#!/usr/bin/env python3
"""Compare stable custom printf callbacks, promoted values, capacity and output."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
from random import Random
import struct
import subprocess
import sys
import tempfile
from check_mips import MODES as MIPS_MODES, cases as mips_cases
from check_sparc import cases as sparc_cases
from check_riscv import cases as riscv_cases
from check_xcore import cases as xcore_cases
from check_sh import MODES as SH_MODES
from stream_corpus import ROOT, WORK


def mcu_cases():
    from check_m68k import cases as m68k_cases
    from check_tricore import cases as tricore_cases

    mode_bits = (0, 2, 4, 8, 16, 32, 64, 126)
    for kind, m, flags, data, _ in m68k_cases():
        if data and flags == 0 and (kind != "all_primary" or m == 13):
            yield 8, mode_bits[m % 8] | ((m // 8) << 31), 0, data
    profiles = (0, 2, 4, 8, 16, 32, 64, 128, 6, 128, 2, 128)
    for kind, m, flags, data, _ in tricore_cases():
        if data and flags in (0, 8) and (kind != "short" or m == 7):
            yield 17, profiles[m], 0, data


def cases(arches):
    if not arches or 0 in arches:
        from arm_printer_cases import cases as arm_cases
        yield from arm_cases()
    if not arches or 3 in arches:
        from x86_printer_cases import cases as x86_cases

        yield from x86_cases()
    yield from mcu_cases()
    for _, m, flags, data, _ in mips_cases():
        if data and flags in (0, 8):
            yield 2, MIPS_MODES[m], 0, data
    for _, m, flags, data, _ in sparc_cases():
        if data and flags in (0, 8):
            yield 5, (0, 1 << 31, 16, (1 << 31) | 16)[m], 0, data
    for _, m, flags, data, _ in xcore_cases():
        if flags == 0 and data:
            yield 7, m << 31, 0, data
    for _, m, flags, data, _ in riscv_cases():
        if flags == 0 and data:
            yield 15, m, 0, data
    for cpu in (2, 4, 8, 32, 64, 96):
        for op in range(256):
            for syntax in (0, 5):
                yield 12, cpu, syntax, bytes([op, 0x9A, 0xBC, 0xDE])
    for cpu in (2, 4, 8, 16, 32, 64, 128, 256, 512, 1024):
        for prefix in (b"", b"\x10", b"\x11", b"\x18"):
            for op in range(256):
                yield 10, cpu, 0, prefix + bytes(
                    [op, 0x8E, 0xF3, 0x42, 0xFF, 0x1C, 0x8]
                )
    for mode in (0, 1, 0x80000000, 0x80000001):
        for op in range(256):
            for regs in (0, 0x12, 0x50):
                yield 14, mode, 0, bytes(
                    [op, regs, 0, 1, 2, 3, 4, 5, 0, 0, 0, 0, 6, 7, 8, 9]
                )
    for mode in SH_MODES:
        endian = "big" if mode >> 31 else "little"
        for op in range(0, 65536, 127):
            yield 16, mode, 0, op.to_bytes(2, endian)
        if mode & 128:
            rng = Random(0xA159 + mode)
            for val in range(0, 65536, 23):
                yield 16, mode, 0, (0xF800 | rng.randrange(1024)).to_bytes(
                    2, endian
                ) + val.to_bytes(2, endian)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "printers")
    p.add_argument("--arch", type=int, action="append")
    args = p.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)

    def rows():
        for a, mode, syntax, b in cases(args.arch):
            if not args.arch or a in args.arch:
                for flags in (0, 1, 4, 6, 7, 8, 17, 26) if a in (0,3) else (0, 1, 6, 7):
                    yield a, mode, syntax, b, flags

    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        binaries = []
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
                    ROOT / "capstone-ffi/tests/printer_hooks.c",
                    lib / "libcapstone.a",
                    *([] if sys.platform == "darwin" else ["-lm", "-ldl", "-lpthread"]),
                    "-o",
                    exe,
                ],
                check=True,
            )
            binaries.append(exe)
        with (t / "input").open("wb") as f:
            for a, m, s, b, flags in rows():
                f.write(struct.pack("<4BI32s", a, flags, len(b), s, m, b))
        results = []
        for exe in binaries:
            with (t / "input").open("rb") as f:
                results.append(subprocess.Popen([exe], stdin=f, stdout=subprocess.PIPE))
        counts = {}
        mismatches = {}
        with (args.output / "mismatches.jsonl").open("w") as out:
            for a, m, s, b, flags in rows():
                lines = [proc.stdout.readline() for proc in results]
                if not all(lines):
                    raise RuntimeError("client stopped early")
                row = counts.setdefault(a, Counter())
                row["cases"] += 1
                fields = [v.rstrip(b"\n").split(b" ", 2) for v in lines]
                row["callbacks"] += int(fields[0][0])
                row["accepted"] += bool(fields[0][2])
                if lines[0] == lines[1]:
                    row["exact"] += 1
                    continue
                for idx, field in enumerate(("calls", "trace", "record")):
                    if fields[0][idx] != fields[1][idx]:
                        row[field + "_differences"] += 1
                mismatches[a] = mismatches.get(a, 0) + 1
                if mismatches[a] <= 12:
                    print(
                        json.dumps(
                            dict(
                                arch=a,
                                mode=m,
                                syntax=s,
                                data=b.hex(),
                                flags=flags,
                                reference=lines[0].decode().rstrip(),
                                rust=lines[1].decode().rstrip(),
                            )
                        ),
                        file=out,
                    )
        for proc in results:
            if proc.stdout.read() or proc.wait():
                raise RuntimeError("client failed")
    summary = json.dumps(counts, indent=2)
    (args.output / "summary.json").write_text(summary + "\n")
    print(summary)
    return bool(mismatches)


if __name__ == "__main__":
    raise SystemExit(main())
