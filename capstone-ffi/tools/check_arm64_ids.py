#!/usr/bin/env python3
"""Audit all Capstone 5.0.9 public ARM64 instruction IDs and replay one witness per ID."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess

from check_arm64 import FIELDS, compare
from check_arm64_callbacks import fixtures
from mips_selectors import leaf_inputs
from stream_corpus import WORK


def controls():
    # All hint keys, both select widths and destination-register extremes.
    for key in range(128):
        yield "hint", 0xd503201f | key << 5
    for width in (0, 1 << 31):
        for op in (0x1a9f07e0, 0x5a9f03e0):
            for cond in range(16):
                for rd in (0, 29, 31):
                    yield "cset", width | op | cond << 12 | rd
    # NEGS register, MSR-based streaming mode controls and DSB aliases.
    for w in (0x6b4b43ef, 0x6b0b03ef, 0xeb0b03ef,
              0xd503467f, 0xd503427f, 0xd503447f, 0xd503477f, 0xd503437f, 0xd503457f,
              0xd5033c9f, 0xd503349f):
        yield "alias", w
    # The handwritten writer covers every pair of bitfield immediates.
    for base in (0x13000000, 0x53000000, 0x93400000, 0xd3400000):
        for immr in range(64):
            for imms in range(64):
                yield "bitfield", base | immr << 16 | imms << 10 | 0x41
    # Probe each pair-transfer selector with disjoint and overlapping registers.
    for base in (0x69000000, 0x68800000, 0x69800000):
        for imm in (0, 1, 63, 64, 127):
            for regs in (0, 0x861, 0x7fff):
                yield "stgp", base | imm << 15 | regs


def items():
    path = WORK / "upstream/arch/AArch64/AArch64GenDisassemblerTables.inc"
    for table in leaf_inputs(path, 3).values():
        for word in table:
            yield "selector", 0, 0, word
    for _, mode, word in fixtures():
        yield "fixture", mode, 0, word
    for source, word in controls():
        yield source, 0, 0, word


def array(source, start):
    return source.split(start, 1)[1].split("};", 1)[0]


def sources():
    upstream = WORK / "upstream"
    arch = upstream / "arch/AArch64"
    header = (upstream / "include/capstone/arm64.h").read_text()
    declarations = re.findall(r"^  ARM64_INS_(\w+)", header, re.M)
    assert declarations[0] == "INVALID" and declarations[-1] == "ENDING"
    canonical = dict(re.findall(r"AArch64_(\w+), ARM64_INS_(\w+)",
                                (arch / "AArch64MappingInsn.inc").read_text()))
    generated = (arch / "AArch64GenAsmWriter.inc").read_text()
    strings = generated.split("static const char AsmStrings[] =", 1)[1].split(";\n", 1)[0]
    mnemonics = {int(offset): name.upper() for offset, name
                 in re.findall(r'/\* (\d+) \*/ "(\w+)', strings)}
    handwritten = (arch / "AArch64InstPrinter.c").read_text()
    named = set(re.findall(r'(?:AsmMnemonic|Ins)\s*=\s*"(\w+)"', handwritten))
    for expr in re.findall(r"AArch64_map_insn\(([^)]+)\)", handwritten):
        named.update(re.findall(r'"(\w+)"', expr))
    producers = set(canonical.values()) | set(mnemonics.values()) | {n.upper() for n in named}

    # These aliases test decoded register classes or feature names. The
    # generated printer ignores the feature conditions; none test an
    # immediate, exclude a register value, or require register equality.
    shadowed = {"CPY": "MOV", "FCPY": "FMOV", "FDUP": "FMOV", "INS": "MOV"}
    rows = {op: (int(start), int(n)) for op, start, n in re.findall(
        r"\{AArch64_(\w+), (\d+), (\d+) \}", array(generated, "PatternsForOpcode OpToPatterns[]"))}
    pats = [tuple(map(int, p)) for p in re.findall(
        r"\{(\d+), (\d+), (\d+), (\d+) \}", array(generated, "AliasPattern Patterns[]"))]
    conds = re.findall(r"\{AliasPatternCond_K_(\w+), [^}]+\}", array(generated, "AliasPatternCond Conds[]"))
    counts = Counter()
    for op, public in canonical.items():
        if public in shadowed:
            first, n = rows[op]
            assert n == 1
            offset, idx, _, count = pats[first]
            assert mnemonics[offset] == shadowed[public]
            assert set(conds[idx:idx + count]) <= {
                "Ignore", "RegClass", "Feature", "OrFeature", "EndOrFeatures"
            }
            counts[public] += 1
    assert len(counts) == len(shadowed)

    # The SBFM/UBFM handwritten branch returns after choosing a shift,
    # extension, insert or extract. STGP's three selectors all call the
    # pair helper, whose transfer-class switch rejects those opcodes.
    exceptions = set(shadowed) | {"SBFM", "UBFM", "STGP"}
    declared = set(declarations[1:-1])
    expected = (declared & producers) - exceptions
    return declarations, expected, {
        "declaration_only": sorted(declared - producers),
        "generated_alias_replacements": shadowed,
        "generated_opcodes_covered": dict(counts),
        "handwritten_alias_replacement": ["SBFM", "UBFM"],
        "pair_decoder_rejects": ["STGP"],
        "printer_spelling_without_public_id": sorted(producers - declared),
    }


def replay(args, initial, declarations, expected):
    by_id = {}
    with (args.output / "reference.txt").open() as ref, (args.output / "rust.txt").open() as rust:
        for (source, _, _, word), left, right in zip(initial, ref, rust, strict=True):
            rec = left.rstrip().rsplit("#", 1)[0]
            if not rec or left != right:
                continue
            fields = rec.split("|")
            by_id.setdefault(int(fields[0]), dict(word=f"{word:08x}", source=source,
                                                  record=dict(zip(FIELDS, fields, strict=True))))
    names = [subprocess.check_output([args.output / lib, "--names"], text=True)
             for lib in ("reference", "rust")]
    header = dict(enumerate(["-", *(n.lower() for n in declarations[1:-1]), "-"]))
    observed = dict((int(k), v) for k, v in (line.split() for line in names[0].splitlines()))
    if names[0] != names[1] or observed != header:
        raise RuntimeError("compiled public name inventory differs from header or between libraries")

    root = args.output
    (root / "witnesses.json").write_text(json.dumps(dict(sorted(by_id.items())), indent=2) + "\n")
    missing = sorted(expected - {declarations[i] for i in by_id})
    extra = sorted({declarations[i] for i in by_id} - expected)
    cases = []
    replay_ids = []
    for ident, row in sorted(by_id.items()):
        # Each block of eight has one API in the common wire encoder.
        for api in range(2):
            for mode in range(4):
                for flags in (0, 32):
                    cases.append(("replay", mode, flags, int(row["word"], 16)))
                    replay_ids.append(str(ident))
    args.output = root / "replay"
    exact = compare(args, cases)
    with (args.output / "reference.txt").open() as ref:
        stable_ids = all(row.split("|", 1)[0] == ident for row, ident in zip(ref, replay_ids, strict=True))
    return dict(compiled_name_queries_per_library=len(observed), exact_id_witnesses=len(by_id),
                replay_requests=len(cases), replay_exact=exact, replay_ids_match=stable_ids,
                missing_exact_witness=missing, unexpected_exact_witness=extra)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=WORK / "reference")
    parser.add_argument("--rust", type=Path, default=WORK / "rust/release")
    parser.add_argument("--output", type=Path, default=WORK / "arm64-ids")
    args = parser.parse_args()
    root = args.output
    initial = list(items())
    exact = compare(args, initial)
    declarations, expected, disposition = sources()
    results = replay(args, initial, declarations, expected)
    report = dict(declared=len(declarations) - 2, assignable=len(expected), discovery_requests=len(initial),
                  discovery_exact=exact, **results, **disposition)
    text = json.dumps(report, indent=2)
    (root / "id-coverage.json").write_text(text + "\n")
    print(text)
    return int(not (exact and report["replay_exact"] and report["replay_ids_match"]
                    and not report["missing_exact_witness"] and not report["unexpected_exact_witness"]))


if __name__ == "__main__":
    raise SystemExit(main())
