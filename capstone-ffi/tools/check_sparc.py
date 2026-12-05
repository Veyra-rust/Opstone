#!/usr/bin/env python3
"""Differentially verify stable SPARC selectors, aliases, memory, branches and V9 mode."""
import argparse
from pathlib import Path
import random
import re
from stream_corpus import WORK, compare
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
    "cc",
    "hint",
    "operands",
    "operand_queries",
)


def cases():
    for p in sorted((WORK / "upstream/suite/MC/Sparc").glob("*.cs")):
        lines = p.read_text().splitlines()
        mode = 3 if "CS_MODE_V9" in lines[0] else 1
        for line in lines[1:]:
            if line.startswith("0x"):
                left, right = line.split(" = ", 1)
                yield "official", mode, 8, bytes(
                    int(n, 16) for n in left.strip().split(",")
                ), right.strip()
    path = WORK / "upstream/arch/Sparc/SparcGenDisassemblerTables.inc"
    rng = random.Random(0x5A4C)
    for m in range(4):

        def item(k, v):
            return k, m, 0, v.to_bytes(4, "big"), None

        for w in leaf_inputs(path)["Sparc32"]:
            yield item("leaf_patterns", w)
        for maj in range(4):
            for op3 in range(64):
                for rs2 in (0, 1, 2, 3, 8, 15, 31):
                    for rd in (0, 1, 2, 3, 8, 15, 31):
                        for low in (0, 0x2000, 0x3FE0):
                            yield item(
                                "selectors",
                                (maj << 30)
                                | (rd << 25)
                                | (op3 << 19)
                                | ((rd ^ rs2) << 14)
                                | low
                                | rs2,
                            )
        for op2 in range(8):
            for cond in range(16):
                for a in range(2):
                    for predict in range(2):
                        for cc in range(4):
                            for disp in (0, 1, 0x3FFF, 0x4000, 0x7FFFF):
                                yield item(
                                    "branch",
                                    a << 29
                                    | cond << 25
                                    | op2 << 22
                                    | cc << 20
                                    | predict << 19
                                    | disp,
                                )
        for _ in range(4096):
            yield item("sampled", rng.getrandbits(32))
        for w in [0x81C7E008, 0x81C3E008, 0x80A04002, 0x81E80000, 0xD5F61016]:
            yield item("alias", w)
        stream = bytes.fromhex("80a0400281c7e00800000000d5f61016000001")
        for n in range(len(stream) + 1):
            for f in (0, 2, 4, 6):
                yield "stream", m, f, stream[:n], None


def normalize(text):
    text = re.sub(r"\b0x[0-9a-f]+", lambda m: str(int(m[0], 16)), text.lower())
    return "".join(text.split()).replace("+-", "-")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "sparc")
    a = p.parse_args()
    a.strict_raw = True
    raise SystemExit(
        0 if compare(a, "sparc", cases, FIELDS, fixture_normalize=normalize) else 1
    )
