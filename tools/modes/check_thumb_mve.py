#!/usr/bin/env python3
"""Check low-overhead loop, MVE addressing and VPT field boundaries and streams."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess

from differential import ROOT, diff, handle, load_capstone, oracle_record

FAMILY = re.compile(
    r"(?:v(?:ld|st)(?:r[bdhw]|[24][0-3])|vctp|vpt|vpst|wls(?:tp)?|dls(?:tp)?|le(?:tp)?|lctp)$"
)
PROFILE = ("CS_MODE_V8", "CS_MODE_MCLASS")


def encode(word, big):
    order = "big" if big else "little"
    if word <= 65535:
        return word.to_bytes(2, order)
    return (word >> 16).to_bytes(2, order) + (word & 65535).to_bytes(2, order)


def candidates(ref):
    source = ref / "suite/MC/ARM"
    words = set()
    for path in sorted(source.glob("*.cs")):
        lines = path.read_text().splitlines()
        if not lines or "CS_MODE_THUMB" not in lines[0]:
            continue
        for line in lines:
            match = re.fullmatch(
                r"(0x[0-9a-fA-F]{2}(?:,0x[0-9a-fA-F]{2}){3}) = ([^ ]+).*", line.strip()
            )
            if match is None:
                continue
            stem = match[2].split(".")[0]
            status = (
                stem in ("vldr", "vstr")
                and re.search(r" (?:p0|vpr|fpscr(?:_nzcvqc)?|fpcxtns|fpcxts),", line)
                is not None
            )
            if (
                not status
                and not FAMILY.fullmatch(stem)
                and not stem.startswith(("vpt", "vpst"))
            ):
                continue
            raw = bytes(int(n, 16) for n in match[1].split(","))
            w = int.from_bytes(raw[:2], "little") << 16 | int.from_bytes(
                raw[2:], "little"
            )
            words.add(w)
            for bit in range(32):
                words.add(w ^ (1 << bit))
            for dest in (0, 4, 6, 7):
                words.add((w & ~(7 << 13)) | (dest << 13))
            for base in (0, 7, 8, 13, 14, 15):
                words.add((w & ~(15 << 16)) | (base << 16))
            for off in (0, 1, 126, 127):
                words.add((w & ~127) | off)
    return sorted(words)


def vpt_streams():
    body = [0xED901E00, 0xEDB4BE38, 0xEC34BE19, 0xFC900E93]
    for mask in range(1, 16):
        for start in (0xFE310F4D, 0xFE010F02):
            w = (start & ~(7 << 13 | 1 << 22)) | (mask & 7) << 13 | (mask >> 3) << 22
            yield [w, *body]
            # Scalar NOP.W consumes a slot. Other body members exercise
            # arithmetic, a modified immediate and a final predicated load.
            yield [w, 0xEE071F43, 0xF3AF8000, 0xEF810C5B, body[0]]
    nested = 0xFE412F02
    yield [nested, nested, nested, nested, *body, *body]
    yield [nested, 0xEE300A81, 0xEE300A81, *body]
    yield [nested, 0xBF08, *body]
    yield [0xBF08, 0xEF810C5B, *body]
    yield [0xBF08, nested, *body]
    yield [nested, 0xF00EE801, 0xF020E801, *body]
    # Vector arithmetic follows VPT slots; scalar lane transfers have their
    # own predicate printer. Compare both mixed streams under all IT masks.
    for cond in (0, 1):
        for mask in range(1, 16):
            yield [
                0xBF00 | cond << 4 | mask,
                0xEE790B30,
                0xEC116F14,
                0xEE1B2FE1,
                0xEE790B30,
            ]
    for op in (0xEE790B30, 0xEC116F14, 0xEE1B2FE1, 0xFE310F08, 0xFE310F4D, 0xEE302F04):
        yield [nested, op, *body]
    # These instructions bypass the reference vector predicate callback.
    for op in (0xD001, 0xB108, 0xB662, 0x0008, 0xFEB86A60, 0xFFB00302, 0xFFBA3500):
        yield [nested, op, *body]


STATUS_REGS = {"vpr", "p0", "fpcxtns", "fpcxts", "fpscr", "fpscr_nzcvqc"}


def selected(mnemonic, operands):
    return FAMILY.fullmatch(mnemonic) is not None or (
        mnemonic in ("vldr", "vstr") and operands.split(",")[0] in STATUS_REGS
    )


def general_counts(directory, handle):
    """Report matching source rows for the same families from the broad fixture run."""
    counts = {}
    for group in ("cases", "mismatches"):
        tally = Counter()
        for row in map(json.loads, (directory / (group + ".jsonl")).open()):
            want = row["want"]
            if (
                row["mode"].startswith("thumb")
                and isinstance(want, dict)
                and "id" in want
            ):
                _, _, operands = want["text"].partition(" ")
                if selected(handle.insn_name(want["id"]), operands):
                    tally[row["source"]] += 1
        counts[group] = dict(sorted(tally.items()))
    return counts


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    p.add_argument("--build", type=Path, default=ROOT / "target/reference-modes")
    p.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/modes_probe"
    )
    p.add_argument("--output", type=Path, default=ROOT / "target/thumb-mve")
    p.add_argument(
        "--general",
        type=Path,
        help="Output directory of a completed modes/differential.py run",
    )
    args = p.parse_args()
    cs = load_capstone(args.reference, args.build)
    args.output.mkdir(parents=True, exist_ok=True)
    counts = Counter()
    samples = []
    mismatches = []

    def flush():
        if not samples:
            return
        lines = subprocess.check_output(
            [args.probe], input="".join(q + "\n" for q, _ in samples), text=True
        ).splitlines()
        if len(lines) != len(samples):
            raise RuntimeError("incomplete probe output")
        for (q, want), line in zip(samples, lines):
            actual = json.loads(line)
            got = actual if isinstance(actual, list) else [actual]
            fields = (
                ["stream_length"]
                if len(got) != len(want)
                else sorted({f for a, b in zip(want, got) for f in diff(a, b)})
            )
            counts["compared"] += 1
            if fields:
                mismatches.append(dict(request=q, fields=fields, want=want, got=got))
        samples.clear()

    words = candidates(args.reference)
    for big in (False, True):
        mode = "thumbbe" if big else "thumb"
        for word in words:
            raw = encode(word, big)
            address = 0xFFFFFFF0 if word & 4 else 0x1002
            h = handle(cs, mode, PROFILE)
            i = next(h.disasm(raw, address, count=1), None)
            if i is None:
                if word >> 27 < 29:
                    continue
                # All four bytes are supplied. Require Rust to distinguish an
                # invalid encoding from truncated input or an unsupported family.
                want = {"error": "invalid"}
                counts["rejected"] += 1
            elif i.size != 4 or not selected(i.insn_name(), i.op_str):
                counts["outside_selected_families"] += 1
                continue
            else:
                want = oracle_record(cs, i, mode)
                counts["decoded"] += 1
            samples.append((f"one {mode}+v8+mclass {address:x} {raw.hex()}", [want]))
            if len(samples) >= 512:
                flush()
        for seq in vpt_streams():
            stream = b"".join(encode(w, big) for w in seq)
            ref = [
                oracle_record(cs, i, mode)
                for i in handle(cs, mode, PROFILE).disasm(stream, 0x1002)
            ]
            if len(ref) != len(seq):
                raise RuntimeError("invalid predicate stream specimen")
            samples.append((f"stream {mode}+v8+mclass 1002 {stream.hex()}", ref))
            counts["streams"] += 1
    flush()
    counts["mismatches"] = len(mismatches)
    (args.output / "mismatches.jsonl").write_text(
        "".join(json.dumps(x) + "\n" for x in mismatches)
    )
    if args.general is not None:
        general = general_counts(args.general, handle(cs, "thumb", PROFILE))
        (args.output / "general.json").write_text(
            json.dumps(general, sort_keys=True, indent=2) + "\n"
        )
        print(json.dumps(general, sort_keys=True))
    print(json.dumps(counts, sort_keys=True))
    (args.output / "summary.json").write_text(
        json.dumps(counts, indent=2, sort_keys=True) + "\n"
    )
    return bool(mismatches) or (
        args.general is not None and bool(general["mismatches"])
    )


if __name__ == "__main__":
    raise SystemExit(main())
