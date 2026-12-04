#!/usr/bin/env python3
"""Run paired, release-mode full-detail benchmarks on a fixed code corpus."""
import argparse
import hashlib
import json
from pathlib import Path
import statistics
import subprocess

from differential import query, mismatches

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--rounds", type=int, default=4000)
parser.add_argument("--samples", type=int, default=5)
parser.add_argument(
    "--probe", type=Path, default=ROOT / "target/release/examples/probe"
)
parser.add_argument(
    "--reference", type=Path, default=ROOT / "target/reference/reference"
)
parser.add_argument("--output", type=Path, default=ROOT / "target/benchmark")
args = parser.parse_args()
if args.rounds < 1 or args.samples < 1:
    parser.error("rounds and samples must be positive")
data = bytes.fromhex((ROOT / "tests/reference/workload.hex").read_text())
args.output.mkdir(parents=True, exist_ok=True)
corpus = args.output / "workload.bin"
corpus.write_bytes(data)
engines = [("capstone", args.reference), ("opstone", args.probe)]
samples = {name: [] for name, _ in engines}
size = len(data) // 4
keys = [f"{0x1000+i:x} 0 {data[i:i+4].hex()}" for i in range(0, len(data), 4)]
baseline = query(args.reference, keys)
candidate = query(args.probe, keys)
for key in keys:
    fields = mismatches(baseline[key], candidate[key])
    if "error" in baseline[key] or fields:
        raise RuntimeError(f"Benchmark corpus mismatch at {key}: {fields}")
for sample in range(args.samples):
    for name, program in engines[:: 1 if sample % 2 == 0 else -1]:
        row = json.loads(
            subprocess.check_output(
                [program, "bench", corpus, str(args.rounds)], text=True
            )
        )
        if row["iterations"] != size * args.rounds:
            raise RuntimeError(
                f"{name} processed {row['iterations']}, expected {size*args.rounds}"
            )
        samples[name].append(row)
rates = {
    name: {
        phase: statistics.median(r["iterations"] / r[phase + "_seconds"] for r in rows)
        for phase in ("decode", "format", "total")
    }
    for name, rows in samples.items()
}
report = {
    "corpus_sha256": hashlib.sha256(data).hexdigest(),
    "corpus_words": size,
    "identical_records": size,
    "rounds_per_sample": args.rounds,
    "samples": samples,
    "median_insn_per_second": rates,
}
(args.output / "benchmark.json").write_text(json.dumps(report, indent=2) + "\n")
print(
    f"Corpus {size} instructions, {args.samples} samples of {args.rounds} rounds per engine"
)
for name, phases in rates.items():
    print(name, *(f"{phase} {int(rate):,} insn/s" for phase, rate in phases.items()))
