#!/usr/bin/env python3
"""Compare complete public records across every observed decoder leaf, in batches.

Uses the upstream fixture, single-bit mutation and sampled-word corpus of
check_raw.py. The first witness for each opcode is additionally exercised with
real operand details, register aliases, offset-only labels, unsigned immediates
and explicit wide immediates. The JSON report is bounded by family and field.
"""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import subprocess

from check_raw import input_corpus
from differential import ROOT, mismatches, query


def inventory(ref):
    arch = ref / "arch/AArch64"
    mapping = (arch / "AArch64GenCSMappingInsn.inc").read_text()
    rows = re.findall(
        r"AArch64_(\w+) /\* (\d+) \*/, AARCH64_INS_\w+,.*?#ifndef CAPSTONE_DIET\s*"
        r"\{[^}]*\}, \{[^}]*\}, \{([^}]*)\}",
        mapping,
        re.S,
    )
    table = (arch / "AArch64GenDisassemblerTables.inc").read_text()
    leaves = set(re.findall(r"MCD_OPC_(?:Try)?Decode,.*?// Opcode: (\w+)", table))
    result = {}
    for name, op, groups in rows:
        if name not in leaves:
            continue
        if any(t in groups for t in ("APPLE", "MUL53", "AMX")):
            family = "Apple"
        elif "SVE" in groups and "SME" in groups:
            family = "Shared SVE/SME"
        else:
            family = next(
                (
                    t
                    for t in ("SME2", "SME", "SVE2", "SVE", "NEON", "FP")
                    if t in groups
                ),
                "Other A64",
            )
        result[int(op)] = (name, family)
    assert len(result) == len(leaves)
    return result


def run(ref, probe, out):
    corpus = input_corpus(ref, 120000, True)
    expected = inventory(ref)
    oracle = ROOT / "target/reference/reference"
    stats = defaultdict(Counter)
    errors = defaultdict(Counter)
    examples = {}
    witnesses = {}
    for i in range(0, len(corpus), 4096):
        chunk = corpus[i : i + 4096]
        data = "".join(f"{int(apple)} {word:08x}\n" for apple, word in chunk)
        raw = subprocess.check_output(
            [oracle, "raw"], input=data, text=True
        ).splitlines()
        batch = []
        for j, ((apple, word), line) in enumerate(zip(chunk, raw, strict=True)):
            op = None if line == "-" else int(line.split(maxsplit=1)[0])
            flags = 2 if apple else 0
            address = 0x100000003 + 4 * (i + j)
            key = f"{address:x} {flags} {word.to_bytes(4,'little').hex()}"
            batch.append((key, op))
            if op is not None and op not in witnesses:
                witnesses[op] = key
                for additional in [4, 8, 16, 32, 64]:
                    batch.append(
                        (
                            f"{address:x} {flags|additional} {word.to_bytes(4,'little').hex()}",
                            op,
                        )
                    )
        keys = [key for key, _ in batch]
        want, got = query(oracle, keys), query(probe, keys)
        for key, op in batch:
            name, family = (
                expected[op] if op is not None else ("unallocated", "Rejected")
            )
            fields = mismatches(want[key], got[key])
            row = stats[family]
            row["requests"] += 1
            row["exact"] += not fields
            if "error" not in want[key] and "error" not in got[key]:
                row["both_decoded"] += 1
                row["text_exact"] += not bool({"mnemonic", "op_str"} & set(fields))
                row["structured_exact"] += not bool(
                    set(fields) - {"mnemonic", "op_str"}
                )
            if fields:
                errors[family].update(fields)
                for field in fields:
                    examples.setdefault(
                        (family, field),
                        dict(
                            request=key,
                            opcode=name,
                            fields=fields,
                            reference=want[key],
                            rust=got[key],
                        ),
                    )
    totals = Counter(family for _, family in expected.values())
    observed = Counter(expected[op][1] for op in witnesses)
    missing = sorted(name for op, (name, _) in expected.items() if op not in witnesses)
    print(
        "Family | opcodes | requests | full matches | structured matches | text matches"
    )
    for family, row in sorted(stats.items()):
        print(
            f'{family} | {observed[family]}/{totals[family]} | {row["requests"]} | {row["exact"]} | '
            f'{row["structured_exact"]} | {row["text_exact"]}'
        )
    summary = {
        "families": stats,
        "fields": errors,
        "observed_opcodes": observed,
        "defined_opcodes": totals,
        "missing_opcodes": missing,
        "examples": list(examples.values()),
    }
    out.parent.mkdir(exist_ok=True, parents=True)
    out.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")
    print(
        f"{len(witnesses)}/{len(expected)} decoder leaf opcodes exercised. Report at {out}"
    )
    if missing or errors:
        raise SystemExit(1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    parser.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/probe"
    )
    parser.add_argument("--output", type=Path, default=ROOT / "target/coverage.json")
    args = parser.parse_args()
    run(args.reference, args.probe, args.output)
