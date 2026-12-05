#!/usr/bin/env python3
"""Compare stable ARM formatter hooks on selector witnesses and seeded ARM/Thumb input."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

from arm_printer_cases import fixtures
from check_arm_sweep import cases as sweep
from mips_selectors import leaf_inputs
from stream_corpus import ROOT, WORK


def inputs(count):
    yield from fixtures()
    for _, mode, flags, data, _ in sweep(count, 0x159):
        if flags == 0 and mode % 2 == 0:
            yield (0, 16, 64, 80, 32, 48, 96, 112)[mode // 2], data
    path = WORK / "upstream/arch/ARM/ARMGenDisassemblerTables.inc"
    for name, words in leaf_inputs(path, 3).items():
        for word in sorted(words):
            if name.startswith("Thumb"):
                shifts = (0,) if name.endswith("16") else (16, 0)
                encoded = b"".join(
                    ((word >> s) & 0xFFFF).to_bytes(2, "little") for s in shifts
                )
                for mode in (16, 48, 80):
                    yield mode, encoded
            else:
                for mode in (0, 64):
                    yield mode, word.to_bytes(4, "little")
                # Normalized NEON words are dispatched via Thumb-2 with its
                # own prefix and halfword byte order.
                top = word >> 24
                if name.startswith("NEONData") and top in (0xF2, 0xF3):
                    word = word & 0xFFFFFF | (0xEF if top == 0xF2 else 0xFF) << 24
                elif name.startswith("NEONLoadStore") and top == 0xF4:
                    word = word & 0xFFFFFF | 0xF9000000
                elif not name.startswith(("VFP", "CoProc", "NEONDup")):
                    continue
                thumb = (word >> 16).to_bytes(2, "little") + (word & 65535).to_bytes(
                    2, "little"
                )
                for mode in (16, 80):
                    yield mode, thumb


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--random-count", type=int, default=12000)
    p.add_argument(
        "--require-records",
        action="store_true",
        help="also require the native decoder to match all reference records",
    )
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "arm-printer-sweep")
    p.add_argument(
        "--allocations",
        action="store_true",
        help="include operator allocation traces and first-use caches",
    )
    args = p.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    words = list(dict.fromkeys(inputs(args.random_count)))

    def requests():
        for mode, b in words:
            for flags in (0, 4, 17, 26):
                yield mode, b, flags

    totals = Counter()
    sources = Counter()
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        runs = []
        with (t / "input").open("wb") as f:
            for mode, b, flags in requests():
                f.write(struct.pack("<4BI32s", 0, flags, len(b), 0, mode, b))
        for lib in (args.reference, WORK / "rust/release"):
            exe = t / ("ref" if lib == args.reference else "rust")
            subprocess.run(
                [
                    os.getenv("CC", "cc"),
                    "-O2",
                    "-std=c11",
                    *(
                        ["-DTRACE_ALLOCATIONS", "-DTRACE_NEW_HANDLE"]
                        if args.allocations
                        else []
                    ),
                    "-I",
                    WORK / "upstream/include",
                    ROOT / "capstone-ffi/tests/printer_hooks.c",
                    lib / "libcapstone.a",
                    *([] if sys.platform == "darwin" else ["-lm", "-lpthread", "-ldl"]),
                    "-o",
                    exe,
                ],
                check=True,
            )
            for opts in (["--plain"], []):
                with (t / "input").open("rb") as f:
                    runs.append(
                        subprocess.Popen([exe, *opts], stdin=f, stdout=subprocess.PIPE)
                    )
        with (args.output / "mismatches.jsonl").open("w") as log:
            for mode, b, flags in requests():
                c, g, r, s = (proc.stdout.readline().rstrip(b"\n") for proc in runs)
                if not all((c, g, r, s)):
                    raise RuntimeError("client stopped early")
                totals["requests"] += 1
                reference = c.split(b" ", 2)[2]
                native = r.split(b" ", 2)[2]
                if reference:
                    totals["reference_decoded"] += 1
                if native:
                    totals["rust_decoded"] += 1
                if reference != native:
                    why = "stock_record" if reference and native else "stock_status"
                    totals[why] += 1
                else:
                    totals["stock_exact"] += 1
                    if g == s:
                        totals["exact"] += 1
                        continue
                    why = "formatter"
                    totals["formatter_differences"] += 1
                if g == s:
                    totals["substituted_equal_with_stock_gap"] += 1
                if not flags or why == "formatter":
                    sources[why] += 1
                    if sources[why] <= 1200:
                        print(
                            json.dumps(
                                dict(
                                    kind=why,
                                    mode=mode,
                                    bytes=b.hex(),
                                    flags=flags,
                                    reference=reference.decode(),
                                    rust=native.decode(),
                                    reference_hook=g.decode(),
                                    rust_hook=s.decode(),
                                )
                            ),
                            file=log,
                        )
        for proc in runs:
            if proc.stdout.read() or proc.wait():
                raise RuntimeError("client failed or emitted excess output")
    (args.output / "summary.json").write_text(json.dumps(totals, indent=2) + "\n")
    print(json.dumps(totals, indent=2))
    return totals["formatter_differences"] != 0 or (
        args.require_records and totals["stock_exact"] != totals["requests"]
    )


if __name__ == "__main__":
    sys.exit(main())
