#!/usr/bin/env python3
"""Compare 5.0.9 x86 public records across positive witnesses, fields, options and independent samples."""
import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import random
import re
import struct
import subprocess
import sys
from stream_corpus import ROOT, WORK
from x86_release_witnesses import witnesses
from x86_public_ids import PublicIds

FIELDS = "id size pc bytes mnemonic op_str prefix opcode rex addr_size modrm sib disp sib_index sib_scale sib_base xop_cc sse_cc avx_cc avx_sae avx_rm eflags modrm_offset disp_offset disp_size imm_offset imm_size implicit_reads implicit_writes groups writeback access_status reads writes op_count operands".split()
OP_FIELDS = "type value size access bcast zero".split()
MODE_LABELS = (16, 32, 64, 0, 6, 10, 12, 14)
PCS = (0, 0x1000, 0x1FFFE, 0xFFFFFFFFFFFFFFF8)


def build(src, exe, archive, internal=False):
    up = WORK / "upstream"
    cc = [os.getenv("CC", "cc"), "-std=c11", "-O2", "-I", up / "include"]
    if internal:
        cc += ["-I", up]
    subprocess.run(
        [
            *cc,
            ROOT / "capstone-ffi/tests" / src,
            archive / "libcapstone.a",
            *([] if sys.platform == "darwin" else ["-lm", "-ldl", "-lpthread"]),
            "-o",
            exe,
        ],
        check=True,
    )


def cases(args, exe, public):
    if not args.random_only:
        by_key = witnesses(args.output, exe)
        yield from public.controls(by_key)
        for mask, effective in ((0, 64), (6, 16), (10, 16), (12, 32), (14, 16)):
            for (width, uid), (data, _, disp, _, _) in sorted(by_key.items()):
                if width != effective:
                    continue
                # Large combined masks can overrun C's nine-element arch_masks
                # for negative absolute offsets. Use zero address offsets here.
                if disp and mask > 8:
                    data = data[:disp] + bytes(len(data) - disp)
                for syntax in range(3):
                    yield "mode_mask", mask, syntax, (uid + syntax) & 3, PCS[
                        uid % 4
                    ], data, uid
            for b in (
                "6c",
                "6d",
                "4875a2",
                "477bafe3",
                "f3a4",
                "f2a6",
                "0f31",
                "c3",
                "e0ef",
                "e1ef",
                "e2ef",
                "e8feffffff",
                "dbe0",
            ):
                for syntax in range(3):
                    for flags in range(8):
                        yield "mode_mask", mask, syntax, flags, PCS[3], bytes.fromhex(
                            b
                        ), 0
        for (mode, uid), (data, modrm, disp, imm, sib) in sorted(by_key.items()):
            for s in range(3):
                for unsigned in (0, 2):
                    yield "positive", mode, s, unsigned | ((s + uid) % 2), PCS[
                        uid % 4
                    ], data, uid
            variants = set()
            for off in (imm, disp):
                if 0 < off < len(data):
                    for fill in (0, 0x7F, 0x80, 0xFF):
                        variants.add(data[:off] + bytes([fill]) * (len(data) - off))
            if 0 < modrm < len(data):
                for mask in (9, 0x38):
                    variants.add(
                        data[:modrm] + bytes([data[modrm] ^ mask]) + data[modrm + 1 :]
                    )
            if sib and modrm + 1 < len(data):
                for v in (0x24, 0xAD, 0xFF):
                    variants.add(data[: modrm + 1] + bytes([v]) + data[modrm + 2 :])
            for n, b in enumerate(sorted(variants - {data})):
                yield "witness_operands", mode, n % 3, (uid + n) % 4, PCS[
                    (uid + n) % 4
                ], b, uid
            if uid % 13 == 0:
                yield "truncated", mode, uid % 3, uid % 2, 0x10FFFE, data[:-1], uid
        for bits in (16, 32, 64):
            for pre in map(bytes.fromhex, ("", "66", "67", "6667", "64", "4f", "2ef2")):
                for opcode in map(
                    bytes.fromhex,
                    ("8b", "8d", "83", "ff", "0fba", "c5f858", "62f17c5858"),
                ):
                    for mr in range(256):
                        data = (
                            pre
                            + opcode
                            + bytes([mr, (mr * 59) & 255])
                            + bytes.fromhex("8001ff7f804020100f")
                        ).ljust(15, b"\0")[:15]
                        yield "address", bits, mr % 3, (mr >> 3) & 3, PCS[
                            (mr >> 6) % 4
                        ], data, 0
            prefixes = tuple(
                map(
                    bytes.fromhex,
                    ("f0", "f2", "f3", "66", "67", "2e", "3e", "48", "40"),
                )
            )
            for x in prefixes:
                for y in prefixes:
                    for z in map(bytes.fromhex, ("", "f2", "f3", "66", "67", "48")):
                        for i, op in enumerate(
                            (
                                "90",
                                "87c8",
                                "0f58c1",
                                "ff20",
                                "83c0ff",
                                "c5f811c8",
                                "0f1f00",
                                "e9fcffffff",
                            )
                        ):
                            yield "prefixes", bits, i % 3, i & 3, PCS[
                                i % 4
                            ], x + y + z + bytes.fromhex(op), 0
    rng = random.Random(args.seed)
    patterns = list(
        map(
            bytes.fromhex,
            (
                "",
                "",
                "",
                "",
                "66",
                "67",
                "0f",
                "0f38",
                "0f3a",
                "660f",
                "f20f",
                "f30f",
                "62",
                "c4",
                "c5",
                "8f",
                "f2f3",
                "66f2",
                "67f3",
                "48",
                "4f",
                "6467",
                "3eff",
                "f0",
                "f2f0",
            ),
        )
    )
    for idx in range(args.count):
        bits = (16, 32, 64)[idx % 3]
        s = (idx // 3) % 3
        pre = rng.choice(patterns)
        d = (pre + rng.randbytes(15))[:15]
        yield "independent", bits, s, (idx // 9) % 8, PCS[(idx // 72) % 4], d, 0


def diff(wa, ga):
    if not wa and not ga:
        return []
    if not wa or not ga:
        return ["false_accept" if ga else "false_reject"]
    result = []
    for field, r, g in zip(FIELDS, wa, ga):
        if r == g:
            continue
        if field != "operands":
            result.append(field)
            continue
        for a, b in zip(r.split("/"), g.split("/")):
            for k, x, y in zip(OP_FIELDS, a.split(":"), b.split(":")):
                if x == y:
                    continue
                if k == "value" and a.startswith("3:") and b.startswith("3:"):
                    result.extend(
                        "op.mem." + part
                        for part, m, n in zip(
                            ("segment", "base", "index", "scale", "disp"),
                            x.split(","),
                            y.split(","),
                            strict=True,
                        )
                        if m != n
                    )
                else:
                    result.append("op." + k)
    if len(wa) != len(ga):
        result.append("detail_presence")
    return sorted(set(result))


def main(args):
    out = args.output
    out.mkdir(exist_ok=True, parents=True)
    witness = out / "witness"
    if not args.random_only:
        build("x86_witness.c", witness, args.reference, True)
    public = None if args.random_only else PublicIds()
    rows = list(cases(args, witness, public))
    inp = out / "queries.bin"
    with inp.open("wb") as f:
        for _, bits, s, fl, pc, b, _ in rows:
            f.write(
                struct.pack("<4BQ16s", MODE_LABELS.index(bits), s, fl, len(b), pc, b)
            )
    paths = []
    for name, lib in [("reference", args.reference), ("rust", args.rust)]:
        binary = out / name
        build("x86_record_corpus.c", binary, lib)
        path = binary.with_suffix(".txt")
        with path.open("wb") as f, inp.open("rb") as r:
            subprocess.run([binary], stdin=r, stdout=f, check=True)
        paths.append(path)
    groups = defaultdict(Counter)
    fields = Counter()
    families = Counter()
    public_ids = set()
    id_witnesses = {}
    with paths[0].open() as ref, paths[1].open() as got, (
        out / "mismatches.jsonl"
    ).open("w") as log:
        for row, a, b in zip(rows, ref, got, strict=True):
            k, m, s, fl, pc, buf, uid = row
            c = groups[k]
            c["cases"] += 1
            aa, ab = a.rstrip("\n").rsplit("#", 1)
            ba, bb = b.rstrip("\n").rsplit("#", 1)
            c["accepted"] += bool(aa)
            c["rust_accepted"] += bool(ba)
            pub = int(aa.split("|", 1)[0]) if aa else 0
            if aa:
                public_ids.add(pub)
            control = k in ("id_control", "predicate_id", "rename", "predicate_rename")
            id_mismatch = control and pub != uid
            expected_name = "lock" if k == "rename" else None
            if k == "predicate_rename":
                expected_name = {
                    (16, 0): "prefixeqb",
                    (16, 3): "vpcmpb",
                    (16, 6): "prefixnleb",
                    (32, 0): "vpcmpeqb",
                    (32, 3): "byte",
                    (32, 6): "vpcmpnleb",
                }[fl & 48, buf[-1]]
            name_mismatch = expected_name is not None and aa.split("|")[4:5] != [
                expected_name
            ]
            if a == b and not (id_mismatch or name_mismatch):
                if pub and pub not in id_witnesses and not fl & 4:
                    id_witnesses[pub] = dict(
                        mode=m, syntax=s, options=fl, address=pc, bytes=buf.hex()
                    )
                c["exact"] += 1
                continue
            want = aa.split("|") if aa else []
            have = ba.split("|") if ba else []
            mismatch = diff(want, have)
            if id_mismatch:
                mismatch.append("expected_public_id")
            if name_mismatch:
                mismatch.append("expected_mnemonic")
            if ab != bb:
                mismatch.append("boundary")
            fields.update(mismatch)
            families[(want or have)[4] if want or have else "(rejected)"] += 1
            print(
                json.dumps(
                    dict(
                        kind=k,
                        mode=m,
                        syntax=s,
                        opts=fl,
                        pc=pc,
                        bytes=buf.hex(),
                        uid=None if control else uid,
                        expected_public_id=uid if control else None,
                        expected_mnemonic=expected_name,
                        fields=mismatch,
                        ref=want,
                        got=have,
                    )
                ),
                file=log,
            )
    header = (WORK / "upstream/include/capstone/x86.h").read_text()
    enum = header.split("typedef enum x86_insn {", 1)[1].split("X86_INS_ENDING", 1)[0]
    public_names = re.findall(r"^\s*X86_INS_(\w+)", enum, re.M)
    report = dict(
        counts=groups,
        fields=fields,
        distinct_public_ids=len(public_ids),
        unobserved_public_names=[
            name for i, name in enumerate(public_names) if i and i not in public_ids
        ],
        families=dict(families.most_common()),
    )
    (out / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    print(dict(groups), dict(fields), families.most_common(12))
    covered = public is None or public.inventory(out, public_ids, id_witnesses)
    return covered and all(c["cases"] == c["exact"] for c in groups.values())


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rust", type=Path, default=WORK / "rust/release")
    p.add_argument("--reference", type=Path, default=ROOT / "target/x86-record-zero")
    p.add_argument("--output", type=Path, default=WORK / "x86-expanded")
    p.add_argument("--count", type=int, default=131072)
    p.add_argument("--seed", type=lambda s: int(s, 0), default=0x583836535441424C)
    p.add_argument("--random-only", action="store_true")
    a = p.parse_args()
    raise SystemExit(0 if main(a) else 1)
