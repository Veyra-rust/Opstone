"""Construct positive mode/opcode witnesses using the 5.0.9 decision tables and decoder."""

from collections import Counter, defaultdict
from functools import cache
import json
import re
import struct
import subprocess
import sys
from stream_corpus import ROOT, WORK

sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tools/modes"))
from check_x86_coverage import prefixes
from gen_x86_lookup import MAPS, array


@cache
def fields(kind):
    if kind == "ONEENTRY":
        return [(0, 0xC1), (0, 0x44)]
    if kind == "SPLITRM":
        return [(0, 0x44), (1, 0xC1)]
    mem = [(n, (n << 3) | 0x44) for n in range(8)]
    if kind == "SPLITREG":
        return mem + [(8 + n, 0xC1 + (n << 3)) for n in range(8)]
    if kind == "SPLITMISC":
        return mem + [(8 + n, 0xC0 + n) for n in range(64)]
    if kind == "FULL":
        return [(n, n) for n in range(256)]
    raise ValueError(kind)


def generate():
    up = WORK / "upstream/arch/X86"
    spec = (up / "X86GenDisassemblerTables.inc").read_text()
    maps = (up / "X86GenDisassemblerTables2.inc").read_text()
    contexts = re.findall(
        r"ENUM_ENTRY\((IC\w*),", (up / "X86DisassemblerDecoderCommon.h").read_text()
    )
    attrs = [
        contexts.index(v)
        for v in re.findall(r"\bIC\w*", array(spec, "x86DisassemblerContexts"))
    ]
    raw = re.sub(r"/\*.*?\*/|//[^\n]*", "", array(spec, "modRMTable"), flags=re.S)
    uids = [int(v, 0) for v in raw.split(",") if v.strip()]
    tables = []
    indexes = []
    for name in MAPS:
        table = "x86Disassembler" + name + "Opcodes"
        tables.append(
            [
                (k, int(v))
                for k, v in re.findall(r"\{ MODRM_(\w+), (\d+) \}", array(maps, table))
            ]
        )
        indexes.append(
            [int(v) for v in array(maps, "index_" + table).split(",") if v.strip()]
        )
    # Prove that each prefix pseudo-ID has exactly its one-byte spelling,
    # across every generated context, including pages omitted by the sampler.
    prefix_bytes = {
        "DATA16_PREFIX": 0x66,
        "LOCK_PREFIX": 0xF0,
        "REPNE_PREFIX": 0xF2,
        "REP_PREFIX": 0xF3,
        "REX64_PREFIX": 0x48,
    }
    prefix_codes = {
        int(n): prefix_bytes[name]
        for name, n in re.findall(
            r"^\s*X86_(\w+)\s*=\s*(\d+),",
            (up / "X86GenInstrInfo.inc").read_text(),
            re.M,
        )
        if name in prefix_bytes
    }
    locations = defaultdict(set)
    for mp, entries in enumerate(tables):
        for i, (kind, start) in enumerate(entries):
            for d, _ in fields(kind):
                uid = uids[start + d] if start else 0
                if uid in prefix_codes:
                    locations[uid].add((mp, i % 256))
    if len(prefix_codes) != 5 or locations != {
        uid: {(0, byte)} for uid, byte in prefix_codes.items()
    }:
        raise ValueError(f"prefix pseudo-opcode locations changed: {locations}")
    seen = set()
    by_uid = Counter()
    sample = set()
    for mode, mp, attr, pre in prefixes():
        page = indexes[mp][attrs[attr]]
        if not page or (mode, mp, page) in seen:
            continue
        seen.add((mode, mp, page))
        for op, (kind, idx) in enumerate(tables[mp][256 * (page - 1) : 256 * page]):
            if not idx:
                continue
            for d, modrm in fields(kind):
                uid = uids[idx + d]
                if not uid or by_uid[mode, uid] >= 12:
                    continue
                for bits in (16, 32) if mode == 32 else (64,):
                    b = (
                        pre
                        + bytes([op, modrm, 0x74, 0x81, 0x93, 0x22, 0x31, 0xC4, 0xFF])
                    ).ljust(15, b"\0")[:15]
                    sample.add((bits, b))
                by_uid[mode, uid] += 1
    for modrm in (0xC1, 0x02):
        for op in range(256):
            for mode in (16, 32, 64):
                sample.add((mode, bytes([0x0F, 0x0F, modrm, op]).ljust(15, b"\0")))
    for path in sorted((up.parents[1] / "suite/MC/X86").glob("*.cs")):
        ls = path.read_text().splitlines()
        bits = next(n for n in (16, 32, 64) if f"CS_MODE_{n}" in ls[0])
        for s in ls[1:]:
            if s.strip() and not s.lstrip().startswith(("#", "//")):
                sample.add(
                    (
                        bits,
                        bytes(int(n, 0) for n in s.split("=")[0].strip().split(","))[
                            :15
                        ],
                    )
                )
    return set(uids) - {0}, sorted(sample)


def witnesses(output, exe):
    expected, rows = generate()
    wire = b"".join(bytes([m, len(b)]) + b.ljust(15, b"\0") for m, b in rows)
    ids = subprocess.check_output([exe], input=wire)
    by_key = {}
    all_uids = set()
    for (m, b), (uid, size, modrm, disp, imm, sib) in zip(
        rows, struct.iter_unpack("<H5B", ids), strict=True
    ):
        if uid and size:
            all_uids.add(uid)
            by_key.setdefault((m, uid), (b[:size], modrm, disp, imm, sib))
    enums = (WORK / "upstream/arch/X86/X86GenInstrInfo.inc").read_text()
    names = {
        int(n): name
        for name, n in re.findall(r"^\s*X86_(\w+)\s*=\s*(\d+),", enums, re.M)
    }
    report = dict(
        leaf_ids=len(expected),
        found_ids=len(all_uids),
        unreached_ids=sorted(expected - all_uids),
        unreached_names=[names[u] for u in sorted(expected - all_uids)],
        outside_leaf_ids=sorted(all_uids - expected),
        positive_by_mode=dict(Counter(m for m, uid in by_key)),
    )
    (output / "witnesses.json").write_text(json.dumps(report, indent=2) + "\n")
    prefix_only = {
        "DATA16_PREFIX",
        "LOCK_PREFIX",
        "REPNE_PREFIX",
        "REP_PREFIX",
        "REX64_PREFIX",
    }
    if set(report["unreached_names"]) != prefix_only or report["outside_leaf_ids"]:
        raise ValueError(f"unexpected 5.0.9 opcode coverage: {report}")
    if report["positive_by_mode"] != {16: 8693, 32: 9215, 64: 14037}:
        raise ValueError(f"unexpected 5.0.9 per-mode coverage: {report}")
    return by_key
