#!/usr/bin/env python3
"""Verify stable PowerPC selectors, branch options, memory and conditional aliases."""
import argparse
import json
from pathlib import Path
import random
import re
from stream_corpus import ROOT, WORK, compare
from mips_selectors import leaf_inputs

FIELDS = (
    "id",
    "size",
    "pc",
    "mnemonic",
    "op_str",
    "bytes",
    "name",
    "groups",
    "implicit_reads",
    "implicit_writes",
    "access_status",
    "branch_condition",
    "branch_hint",
    "updates_cr0",
    "operands",
    "operand_queries",
)


def official():
    for p in sorted((WORK / "upstream/suite/MC/PowerPC").glob("*.cs")):
        lines = p.read_text().splitlines()
        flag = 16 if "NOREGNAME" in lines[0] else 0
        for line in lines[1:]:
            if line.startswith("0x"):
                left, right = line.split(" = ", 1)
                yield "official", 1, 8 | flag, bytes(
                    int(n, 16) for n in left.strip().split(",")
                ), right.strip()


def cases():
    yield from official()
    path = WORK / "upstream/arch/PowerPC/PPCGenDisassemblerTables.inc"
    patterns = leaf_inputs(path, 3)
    rng = random.Random(0x505043)
    for mode in range(12):
        endian = "big" if mode % 2 else "little"

        def emit(kind, word, flags=0):
            return kind, mode, flags, word.to_bytes(4, endian), None

        tables = ["32"]
        if mode // 2 in (3, 5):
            tables.append("QPX32")
        elif mode // 2 == 4:
            tables.append("PS32")
        for table in tables:
            for word in patterns[table]:
                yield emit("leaf_" + table, word)
        for _ in range(4096):
            yield emit("sampled", rng.getrandbits(32), 16 if rng.randrange(2) else 0)
        for flags in (0, 16):
            for word in [
                0x60000000,
                0x7C832378,
                0x4E800020,
                0x3800FFFF,
                0x80640014,
                0x4280FFFC,
                0xFFFFFFFF,
                0x7E0003AC,
            ]:
                yield emit("syntax", word, flags)
        # Exhaust branch option, CR bit and displacement extremes in one endian of each syntax.
        if mode in (0, 1):
            for bo in range(32):
                for bi in range(32):
                    for tail in (0, 4, 0x7FFC, 0x8000, 0xFFFC):
                        for aa_lk in range(4):
                            yield emit(
                                "condition",
                                (16 << 26) | (bo << 21) | (bi << 16) | tail | aa_lk,
                                16 * mode,
                            )
                    for xo in (16, 528):
                        for hint in range(4):
                            for link in range(2):
                                yield emit(
                                    "register_branch",
                                    (19 << 26)
                                    | (bo << 21)
                                    | (bi << 16)
                                    | (hint << 11)
                                    | (xo << 1)
                                    | link,
                                    16 * mode,
                                )
        if mode in (0, 1):
            for word in (
                0x7C2000AC,
                0x7C6000AC,
                0x7C4004AC,
                0x7C40003C,
                0xF0000250,
                0x548300BE,
            ):
                yield emit("selector_alias", word, mode * 16)
            for xo in (339, 371, 467, 323, 451):
                for spr in range(1024):
                    yield emit(
                        "special_register",
                        31 << 26 | 3 << 21 | spr << 11 | xo << 1,
                        mode * 16,
                    )
            for n in range(32):
                for opcode in (2, 3):
                    yield emit("trap", opcode << 26 | n << 21 | 2 << 16 | 0xF001)
                for xo in (4, 68, 54, 246, 278, 598):
                    yield emit(
                        "selector_alias",
                        31 << 26 | n << 21 | 2 << 16 | 3 << 11 | xo << 1,
                    )
            for rc in range(2):
                for sh in range(32):
                    for mb, me in (
                        (0, 31 - sh),
                        (32 - sh, 31),
                        (0, 31),
                        (sh, 31),
                        (0, sh),
                    ):
                        if mb < 32:
                            yield emit(
                                "rotate",
                                21 << 26
                                | 5 << 21
                                | 2 << 16
                                | sh << 11
                                | mb << 6
                                | me << 1
                                | rc,
                            )
            for a, b in ((0, 1), (1, 2), (0, 0), (2, 2)):
                for xo in (33, 129, 193, 225, 257, 289, 417, 449):
                    yield emit(
                        "cr_alias", 19 << 26 | 1 << 21 | a << 16 | b << 11 | xo << 1
                    )
            for first in (0x7C832379, 0x40C60004, 0x40E60004):
                for second in (0x7C832378, 0x54622036, 0x786226E4, 0x7E00022C):
                    data = first.to_bytes(4, endian) + second.to_bytes(4, endian)
                    yield "reused_slot", mode, 2, data, None
        stream = (
            b"".join(
                w.to_bytes(4, endian) for w in (0x60000000, 0, 0x4280FFFC, 0x7C832378)
            )
            + b"\x00\x01"
        )
        for length in range(len(stream) + 1):
            for flags in (0, 2, 4, 6):
                yield "stream", mode, flags, stream[:length], None


def normalize(s):
    s = re.sub(r"\b0x[0-9a-f]+", lambda m: str(int(m[0], 16)), s.lower())
    # One upstream fixture declares default syntax but spells its operands numerically.
    s = re.sub(r"\b(?:cr|vs|r|v|q|f)(?=\d+\b)", "", s)
    return "".join(s.split())


def reachable_ids(path):
    """Bound exported IDs by decoder leaves, printer precedence and public alias IDs."""
    tables = {
        k: set(re.findall(r"// Opcode: (\w+)", body))
        for k, body in re.findall(
            r"DecoderTable(\w+)\[\] = \{(.*?)\};", path.read_text(), re.S
        )
    }
    leaves = tables["32"] | tables["PS32"] | tables["QPX32"]
    ids = {
        name: int(value)
        for name, value in re.findall(
            r"^PPC_INS_(\w+) = (\d+)$",
            (WORK / "upstream/bindings/python/capstone/ppc_const.py").read_text(),
            re.M,
        )
    }
    suffixes = {
        "gBC": "",
        "gBCA": "a",
        "gBCCTR": "ctr",
        "gBCCTRL": "ctrl",
        "gBCL": "l",
        "gBCLA": "la",
        "gBCLR": "lr",
        "gBCLRL": "lrl",
    }
    result = set()
    for line in (ROOT / "src/powerpc/data/writer.rs").read_text().splitlines():
        head = re.match(r'    Desc\("(\w+)",(\d+)', line)
        if not head or head[1] not in leaves:
            continue
        op, base = head[1], int(head[2])
        if op in suffixes:
            # All branch option and condition-field combinations use printAliasBcc.
            for cond in (
                "dnzf",
                "dzf",
                "ne",
                "le",
                "ge",
                "ns",
                "dnzt",
                "dzt",
                "eq",
                "gt",
                "lt",
                "so",
                "dnz",
                "dz",
            ):
                name = ("b" + cond + suffixes[op]).upper()
                result.add(ids.get(name, base))
        else:
            result.add(base)
            # Alias ends with its public ID, branch condition and template bytes.
            result.update(int(n) for n in re.findall(r"\),(\d+),\d+,&\[[\d,]*\]\)", line))
    result.update(
        ids[k]
        for k in (
            "MR",
            "SLWI",
            "SRWI",
            "SLDI",
            "DCBT",
            "DCBTST",
            "DCBTSTT",
            "DCBF",
            "DCBFL",
            "DCBFLP",
        )
    )
    result.discard(0)
    return result


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--reference", type=Path, default=WORK / "reference")
    ap.add_argument("--output", type=Path, default=WORK / "powerpc")
    a = ap.parse_args()
    a.strict_raw = True
    exact = compare(a, "powerpc", cases, FIELDS, fixture_normalize=normalize)
    summary = json.loads((a.output / "summary.json").read_text())
    found = set(summary["decoded_ids"])
    expected = reachable_ids(
        WORK / "upstream/arch/PowerPC/PPCGenDisassemblerTables.inc"
    )
    if expected != found:
        raise SystemExit(
            f"ID coverage differs: missing {sorted(expected-found)}, unexpected {sorted(found-expected)}"
        )
    if (
        summary["counts"]["official"]["fixture_rust_normalized"]
        != summary["counts"]["official"]["cases"]
    ):
        raise SystemExit("an upstream assembly expectation differs")
    raise SystemExit(0 if exact else 1)
