#!/usr/bin/env python3
"""Exercise both public C entry points on BPF fixtures and encoding spaces."""
import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"
FIELDS = (
    "id",
    "size",
    "address",
    "mnemonic",
    "op_str",
    "bytes",
    "name",
    "groups",
    "implicit_read",
    "implicit_write",
    "registers_read",
    "registers_written",
    "operands",
    "operand_queries",
    "nonregister_access",
)


def cases():
    for m in range(4):
        order = "big" if m & 2 else "little"
        extended = m & 1
        name = ("extended" if extended else "classic") + (
            "-be.cs" if m & 2 else "-all.cs"
        )
        fixture = WORK / "upstream/suite/MC/BPF" / name
        for line in fixture.read_text().splitlines():
            if not line or line.startswith(("#", "//")):
                continue
            code, expected = line.split(" = ", 1)
            yield "fixture", m, 0, bytes(
                int(v, 16) for v in code.split(",")
            ), expected.strip()
        for op in range(256 if extended else 65536):
            register_bytes = range(256) if extended else (0,)
            for regs in register_bytes:
                opcode = bytes([op, regs]) if extended else op.to_bytes(2, order)
                imm = (10 if (op & 0xFF) == 0x8D else 0xDEADBEEF).to_bytes(4, order)
                data = opcode + b"\xff\xfe" + imm
                if extended and op == 0x18:
                    data += b"\xff\x01\x02\x03" + (0xFEDCBA98).to_bytes(4, order)
                yield "encoding", m, 0, data, None
        for op in (0x18, 0x95, 0xFF):
            data = (bytes([op, 0x21]) if extended else op.to_bytes(2, order)) + bytes(
                range(2, 16)
            )
            for n in range(17):
                yield "length", m, 0, data[:n], None
        if extended:
            for op in (0x8D, 0xD4, 0xDC, 0xD7):
                for n in (0, 1, 9, 10, 11, 15, 16, 32, 64, 256, 0x80000000, 0xFFFFFFFF):
                    yield "immediate", m, 0, bytes([op, 1, 0, 0]) + n.to_bytes(
                        4, order
                    ), None
        wide = bytes([0x18, 0]) + bytes.fromhex("1010aabbccddfefdfcfbdeadbeef")
        normal = (
            bytes([0xB7, 2, 0, 0, 8, 0, 0, 0])
            if extended
            else (0x80).to_bytes(2, order) + bytes(6)
        )
        for data in (
            normal * 4,
            wide + normal,
            normal + b"\xff" * 8 + normal + normal,
            normal + wide[:13],
            bytes(3),
        ):
            for flags in (2, 6):
                yield "stream", m, flags, data, None


def compare(args):
    counts = defaultdict(Counter)
    diffs = Counter()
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
                    str(ROOT / "capstone-ffi/tests/bpf_corpus.c"),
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
                    if fixture:
                        fields = recs.split("|")
                        text = " ".join(fields[3:5]).rstrip()
                        if text != fixture:
                            raise RuntimeError(
                                f"{data.hex()} upstream text {text!r} differs from fixture {fixture!r}"
                            )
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
                            k for k, a, b in zip(FIELDS, wc, gc) if a != b
                        )
                        if len(wc) != len(gc):
                            mismatches.add("details")
                    if mismatches == {"nonregister_access"}:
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
    report = dict(counts=counts, mismatch_fields=diffs)
    text = json.dumps(report, indent=2)
    (args.output / "summary.json").write_text(text + "\n")
    print(text)
    return all(
        r["cases"] == r["raw_exact" if args.strict_raw else "defined_exact"]
        for r in counts.values()
    )


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "bpf")
    p.add_argument(
        "--strict-raw",
        action="store_true",
        help="also require identical unassigned access bytes on nonregister operands",
    )
    raise SystemExit(not compare(p.parse_args()))
