"""Differential runner shared by instruction streams and exhaustive mode tests."""

from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"


def compare(
    args,
    architecture,
    cases,
    field_names,
    unassigned=frozenset(),
    fixture_normalize=None,
    collect_witnesses=False,
):
    counts = defaultdict(Counter)
    diffs = Counter()
    ids = set()
    witnesses = {}
    args.output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        folder = Path(temp)
        commands = []
        for engine, libdir in (
            ("reference", args.reference),
            ("rust", WORK / "rust/release"),
        ):
            executable = folder / engine
            subprocess.run(
                [
                    os.getenv("CC", "cc"),
                    "-std=c11",
                    "-O2",
                    "-I",
                    str(WORK / "upstream/include"),
                    str(ROOT / f"capstone-ffi/tests/{architecture}_corpus.c"),
                    str(libdir / "libcapstone.a"),
                    *([] if sys.platform == "darwin" else ["-ldl", "-lm", "-lpthread"]),
                    "-o",
                    executable,
                ],
                check=True,
            )
            commands.append(executable)
        requests = folder / "requests"
        with requests.open("wb") as f:
            for kind, m, flags, data, _ in cases():
                for api in (0, 1):
                    f.write(
                        bytes([m, flags | api, len(data), m >> 1])
                        + data.ljust(32, b"\0")
                    )
        readers = []
        for cmd in commands:
            with requests.open("rb") as f:
                readers.append(
                    subprocess.Popen([cmd], stdin=f, stdout=subprocess.PIPE, text=True)
                )
        with (args.output / "mismatches.jsonl").open("w") as log:
            for kind, m, flags, data, fixture in cases():
                for api in (0, 1):
                    left, right = (
                        reader.stdout.readline().rstrip("\n") for reader in readers
                    )
                    if not left or not right:
                        raise RuntimeError("client stopped before exhausting cases")
                    row = counts[kind]
                    row["cases"] += 1
                    recs, meta = left.rsplit("#", 1)
                    row["accepted"] += bool(recs)
                    if recs:
                        ids.update(
                            int(item.split("|", 1)[0])
                            for item in recs.split(";")
                            if not item.startswith("0|")
                        )
                    if collect_witnesses and recs and left == right:
                        for item in recs.split(";"):
                            fields = item.split("|", 6)
                            ident = int(fields[0])
                            if ident and ident not in witnesses:
                                witnesses[ident] = {
                                    "mode_index": m,
                                    "address": fields[2],
                                    "bytes": fields[5],
                                    "mnemonic": fields[3],
                                    "operands": fields[4],
                                }
                    if fixture:
                        fields = recs.split("|")
                        text = " ".join(fields[3:5]).rstrip()
                        if fixture_normalize is None:
                            if text != fixture:
                                raise RuntimeError(
                                    f"{data.hex()} upstream text {text!r} differs from fixture {fixture!r}"
                                )
                        else:
                            rust_fields = right.rsplit("#", 1)[0].split("|")
                            rust_text = " ".join(rust_fields[3:5]).rstrip()
                            for label, actual in (
                                ("reference", text),
                                ("rust", rust_text),
                            ):
                                row[f"fixture_{label}_literal"] += actual == fixture
                                row[f"fixture_{label}_normalized"] += fixture_normalize(
                                    actual
                                ) == fixture_normalize(fixture)
                    if left == right:
                        row["raw_exact"] += 1
                        row["defined_exact"] += 1
                        continue
                    theirs, m2 = right.rsplit("#", 1)
                    mismatches = set()
                    if meta != m2:
                        mismatches.add("boundary")
                    w = recs.split(";") if recs else []
                    g = theirs.split(";") if theirs else []
                    if len(w) != len(g):
                        mismatches.add("status")
                    for wr, gr in zip(w, g):
                        wc, gc = wr.split("|"), gr.split("|")
                        mismatches.update(
                            k for k, a, b in zip(field_names, wc, gc) if a != b
                        )
                        if len(wc) != len(gc):
                            mismatches.add("details")
                    if mismatches <= unassigned:
                        row["defined_exact"] += 1
                    diffs.update(mismatches)
                    if sum(diffs.values()) <= 500:
                        print(
                            json.dumps(
                                dict(
                                    kind=kind,
                                    mode=m,
                                    flags=flags | api,
                                    input=data.hex(),
                                    fields=sorted(mismatches),
                                    reference=left,
                                    rust=right,
                                )
                            ),
                            file=log,
                        )
        for reader in readers:
            if reader.stdout.read() or reader.wait():
                raise RuntimeError("C client failed or emitted extra rows")
    report = dict(counts=counts, mismatch_fields=diffs, decoded_ids=sorted(ids))
    if collect_witnesses:
        (args.output / "witnesses.json").write_text(
            json.dumps(dict(sorted(witnesses.items())), indent=2) + "\n"
        )
    text = json.dumps(report, indent=2)
    (args.output / "summary.json").write_text(text + "\n")
    print(text)
    return all(
        r["cases"] == r["raw_exact" if args.strict_raw else "defined_exact"]
        for r in counts.values()
    )
