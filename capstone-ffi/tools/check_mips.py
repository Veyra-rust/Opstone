#!/usr/bin/env python3
"""Compare 5.0.9 MIPS structured records, public APIs, mode variants and byte order."""
import argparse
import random
import re
from pathlib import Path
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
    "operands",
    "operand_queries",
)
BIG = 1 << 31
MODES = (
    4,
    BIG | 4,
    8,
    BIG | 8,
    20,
    BIG | 20,
    64,
    BIG | 64,
    72,
    BIG | 72,
    132,
    BIG | 132,
    36,
    BIG | 36,
    0,
    68,
)


def cases():
    for path in sorted((WORK / "upstream/suite/MC/Mips").glob("*.cs")):
        lines = path.read_text().splitlines()
        header = lines[0]
        mode = (
            (8 if "CS_MODE_MIPS64" in header else 4)
            | (16 if "CS_MODE_MICRO" in header else 0)
            | (BIG if "CS_MODE_BIG_ENDIAN" in header else 0)
        )
        for line in lines[1:]:
            if not line.strip().startswith("0x"):
                continue
            left, right = line.split(" = ", 1)
            yield "official", MODES.index(mode), 8, bytes(
                int(n, 16) for n in left.strip().split(",")
            ), right.strip()
    for mode in (4, 5):
        for n in range(65536):
            yield "micro16", mode, 0, n.to_bytes(
                2, "big" if mode == 5 else "little"
            ), None
    rng = random.Random(0x5C0DE)
    for mode, bits in enumerate(MODES):
        order = "big" if bits & BIG else "little"

        def word(n):
            if bits & 16:
                return (n >> 16).to_bytes(2, order) + (n & 65535).to_bytes(2, order)
            return n.to_bytes(4, order)

        patterns = leaf_inputs(
            WORK / "upstream/arch/Mips/MipsGenDisassemblerTables.inc"
        )
        tables = ("MicroMips32",) if bits & 16 else ("Mips32",)
        if bits & 8:
            tables += ("Mips6432",)
        if bits & 64:
            tables += ("Mips32r6_64r632", "Mips32r6_64r6_GP6432")
        if bits & 128:
            tables += ("COP3_32",)
        for tab in tables:
            for pattern in patterns[tab]:
                yield "leaf_patterns", mode, 0, word(pattern), None
        if not bits & 16:
            yield "hardware", mode, 0, word(0x7C02E83B), None
        for major in range(64):
            for minor in range(64):
                lo = rng.getrandbits(26) >> 6 << 6
                yield "selectors", mode, 0, word(major << 26 | lo | minor), None
        for major in (0, 1, 4, 5, 6, 7, 8, 17, 22, 23, 24, 31, 32, 47, 48, 53, 56, 63):
            for rs, rt in ((0, 0), (0, 7), (3, 3), (4, 7), (7, 4), (31, 0), (31, 31)):
                for n in (0, 1, 0xFF, 0x7FFF, 0x8000, 0xFFFF):
                    yield "boundaries", mode, 0, word(
                        major << 26 | rs << 21 | rt << 16 | n
                    ), None
        stream = word(0x24420001) + word(0xFFFFFFFF) + word(0x400000) + b"\x00\x01\x02"
        for n in (0, 1, 2, 3, 4, 6, 8, 12, len(stream)):
            for flags in (0, 2, 4, 6):
                yield "stream", mode, flags, stream[:n], None


def normalize(text):
    # MC fixtures mix ABI register names and architectural register numbers.
    registers = (
        "zero at v0 v1 a0 a1 a2 a3 t0 t1 t2 t3 t4 t5 t6 t7 "
        "s0 s1 s2 s3 s4 s5 s6 s7 t8 t9 k0 k1 gp sp fp ra"
    ).split()
    text = re.sub(
        r"\$(\w+)",
        lambda m: "$" + str(registers.index(m[1])) if m[1] in registers else m[0],
        text.lower(),
    )
    text = re.sub(r"\b0x[0-9a-f]+", lambda m: str(int(m[0], 16)), text)
    text = re.sub(r"(?<![\w$])0\(\$", "($", text)
    return "".join(text.split())


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "mips")
    a = p.parse_args()
    a.strict_raw = True
    raise SystemExit(
        0 if compare(a, "mips", cases, FIELDS, fixture_normalize=normalize) else 1
    )
