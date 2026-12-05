#!/usr/bin/env python3
"""Compare generic coprocessor records and check for overlapping VFP/MVE encodings."""
import argparse
from collections import Counter
import json
from pathlib import Path
import random
import subprocess

from differential import ROOT, diff, handle, load_capstone, oracle_record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    parser.add_argument("--build", type=Path, default=ROOT / "target/reference-modes")
    parser.add_argument("--probe", type=Path, default=ROOT / "target/release/examples/modes_probe")
    parser.add_argument("--count", type=int, default=5000, help="encodings per profile")
    parser.add_argument("--strict", action="store_true")
    args = parser.parse_args()
    cs = load_capstone(args.reference, args.build)
    prefixes = ("cdp", "mcr", "mrc", "mrrc", "ldc", "stc")
    rows = []
    rng = random.Random(112)
    for mode in ("arm", "thumb", "arm+v8", "thumb+v8", "thumb+mclass", "thumb+v8+mclass"):
        arch, *flags = mode.split("+")
        h = handle(cs, arch, tuple("CS_MODE_" + f.upper() for f in flags))
        for _ in range(args.count):
            pred = rng.randrange(16) if arch == "arm" else rng.randrange(14, 16)
            word = pred << 28 | rng.choice((12, 13, 14)) << 24 | rng.getrandbits(24)
            data = word.to_bytes(4, "little")
            if arch == "thumb":
                data = data[2:] + data[:2]
            insn = next(h.disasm(data, 0, 1), None)
            want = oracle_record(cs, insn, arch) if insn else {"error": "rejected"}
            rows.append((f"one {mode} 0 {data.hex()}", want))
    output = subprocess.check_output([args.probe], text=True, input="".join(k+"\n" for k, _ in rows))
    stats = Counter()
    mismatches = []
    for (key, want), line in zip(rows, output.splitlines(), strict=True):
        got = json.loads(line)
        stats["windows"] += 1
        if not any(r.get("text", "").startswith(prefixes) for r in (want, got)):
            continue
        stats["coprocessor_records"] += 1
        fields = diff(want, got)
        if fields:
            mismatches.append(dict(input=key, fields=fields, reference=want, rust=got))
        else:
            stats["exact"] += 1
    path = ROOT / "target/mode-differential/coprocessor-results.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(dict(stats=stats, mismatches=mismatches), indent=2) + "\n")
    print(dict(stats), f"{len(mismatches)} mismatches")
    if mismatches and args.strict:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
