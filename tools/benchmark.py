#!/usr/bin/env python3
"""Run paired, release-mode full-detail benchmarks on a fixed code corpus."""
import argparse
import platform
import hashlib
import json
from pathlib import Path
import statistics
import subprocess

from differential import query, mismatches

ROOT = Path(__file__).resolve().parents[1]


def preflight(mode, data, rust_probe, c_ref, checkout):
    if mode == "a64":
        keys = [f"{0x1000+i:x} 0 {data[i:i+4].hex()}" for i in range(0, len(data), 4)]
        baseline, candidate = query(c_ref, keys), query(rust_probe, keys)
        for key in keys:
            fields = mismatches(baseline[key], candidate[key])
            if "error" in baseline[key] or fields:
                raise RuntimeError(f"Benchmark corpus mismatch at {key}: {fields}")
        return len(keys)
    from modes.differential import diff, handle, load_capstone, oracle_record

    cs = load_capstone(checkout, c_ref.parent)
    decoded = list(handle(cs, mode, ()).disasm(data, 0x1000))
    if sum(i.size for i in decoded) != len(data):
        raise RuntimeError("incomplete reference benchmark decode")
    cmd = [rust_probe.with_name("modes_probe")]
    output = subprocess.check_output(
        cmd, input=f"stream {mode} 1000 {data.hex()}\n", text=True
    )
    for ref, got in zip(decoded, json.loads(output), strict=True):
        fields = diff(oracle_record(cs, ref, mode), got)
        if fields:
            raise RuntimeError(f"{mode} corpus mismatch at {ref.address:#x}: {fields}")
    return len(decoded)


def run(args, mode):
    a64 = mode == "a64"
    code = Path("workload.hex") if a64 else Path("modes", mode + ".hex")
    data = bytes.fromhex((ROOT / "tests/reference" / code).read_text())
    c_ref = (
        args.reference
        or ROOT / "target" / ("reference" if a64 else "reference-modes") / "reference"
    )
    output = args.output or ROOT / "target" / ("benchmark" if a64 else "mode-benchmark")
    if not a64:
        output = output / mode
    output.mkdir(parents=True, exist_ok=True)
    corpus = output / "workload.bin"
    corpus.write_bytes(data)
    engines = [("capstone", c_ref), ("opstone", args.probe)]
    samples = {name: [] for name, _ in engines}
    size = preflight(mode, data, args.probe, c_ref, args.checkout)
    for sample in range(args.samples):
        for name, program in engines[:: 1 if sample % 2 == 0 else -1]:
            row = json.loads(
                subprocess.check_output(
                    [program, "bench", mode, corpus, str(args.rounds)], text=True
                )
            )
            if row["iterations"] != size * args.rounds:
                raise RuntimeError(
                    f"{name} instruction count differs from {size*args.rounds}"
                )
            samples[name].append(row)
    rates = {
        name: {
            phase: statistics.median(
                r["iterations"] / r[phase + "_seconds"] for r in rows
            )
            for phase in ("decode", "format", "total")
        }
        for name, rows in samples.items()
    }
    report = {
        "mode": mode,
        "host": platform.platform(),
        "corpus_sha256": hashlib.sha256(data).hexdigest(),
        "corpus_bytes": len(data),
        "corpus_instructions": size,
        "identical_records": size,
        "rounds_per_sample": args.rounds,
        "samples": samples,
        "median_insn_per_second": rates,
    }
    if a64:
        report["corpus_words"] = size
    (output / "benchmark.json").write_text(json.dumps(report, indent=2) + "\n")
    print(
        f"{mode}: {size} instructions, {args.samples} samples of {args.rounds} rounds per engine"
    )
    for name, phases in rates.items():
        print(
            name, *(f"{phase} {int(rate):,} insn/s" for phase, rate in phases.items())
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rounds", type=int, default=4000)
    parser.add_argument("--samples", type=int, default=5)
    parser.add_argument(
        "--mode",
        choices=("a64", "arm", "thumb", "x32", "x64", "new-modes"),
        default="a64",
    )
    parser.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/probe"
    )
    parser.add_argument("--reference", type=Path, help="compiled reference executable")
    parser.add_argument("--checkout", type=Path, default=Path("/Volumes/owc/capstone"))
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.rounds < 1 or args.samples < 1:
        parser.error("rounds and samples must be positive")
    for mode in (
        ("arm", "thumb", "x32", "x64") if args.mode == "new-modes" else [args.mode]
    ):
        run(args, mode)


if __name__ == "__main__":
    main()
