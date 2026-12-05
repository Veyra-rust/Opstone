#!/usr/bin/env python3
"""Check all 16-bit parcels plus RV32/RV64 base, extension and alias selectors."""
import argparse
from pathlib import Path
from stream_corpus import WORK, compare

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
    "effective_address",
    "operands",
    "operand_queries",
)


def cases():
    def word(n):
        return n.to_bytes(4, "little")

    for m in (1, 2):
        file = WORK / "upstream/suite/MC/RISCV" / f"insn-riscv{32*m}.s.cs"
        for line in file.read_text().splitlines():
            if not line.strip() or line.startswith(("#", "//")):
                continue
            left, right = line.split(" = ", 1)
            yield "fixture", m, 0, bytes(
                int(n, 16) for n in left.split(",")
            ), right.strip()
    for m in (1, 2, 5, 6):
        for parcel in range(65536):
            yield "parcel", m, 0, parcel.to_bytes(2, "little"), None
    for m in (1, 2):
        ops = (
            0x03,
            0x07,
            0x0F,
            0x13,
            0x17,
            0x1B,
            0x23,
            0x27,
            0x2F,
            0x33,
            0x37,
            0x3B,
            0x43,
            0x47,
            0x4B,
            0x4F,
            0x53,
            0x63,
            0x67,
            0x6F,
            0x73,
        )
        for op in ops:
            for funct in range(128):
                for rm in range(8):
                    srcs = (
                        (0, 1, 2, 3, 7)
                        if op in (0x53, 0x73)
                        else (0, 9) if op == 0x2F else (4,)
                    )
                    for rs2 in srcs:
                        value = (
                            op
                            | (5 << 7)
                            | (rm << 12)
                            | (3 << 15)
                            | (rs2 << 20)
                            | (funct << 25)
                        )
                        yield "selectors", m, 0, word(value), None
        for pred in range(16):
            for succ in range(16):
                yield "fence", m, 0, word(0x0F | (pred << 24) | (succ << 20)), None
        for fence in (0x0000100F, 0x8330000F):
            yield "fence", m, 0, word(fence), None
        # Alias predicates include zero-register, equality and immediate constraints.
        for op in (0x13, 0x1B, 0x33, 0x3B, 0x53, 0x63, 0x67, 0x6F, 0x73):
            for rd in (0, 1, 2, 7):
                for rs1 in (0, 1, rd, 7):
                    for rm in range(8):
                        for immediate in (
                            0,
                            1,
                            2,
                            3,
                            7,
                            0x400,
                            0x400 | rs1,
                            0xC00,
                            0xC01,
                            0xC02,
                            0xC80,
                            0xC81,
                            0xC82,
                            0xFFF,
                        ):
                            yield "alias", m, 0, word(
                                op
                                | (rd << 7)
                                | (rm << 12)
                                | (rs1 << 15)
                                | (immediate << 20)
                            ), None
        for imm in (0, 1, 2, 0x100, 0x101, 0x102, 0x105, 0x120, 0x302, 0x7B2, 0xC00):
            yield "system", m, 0, word(0x73 | (imm << 20)), None
    for m in range(8):
        for data in (
            word(0x13),
            word(0x3300606F),
            bytes.fromhex("0100"),
            word(0xC0001073),
            word(0x1B),
            word(0xFFFFFFFF),
        ):
            for n in range(len(data) + 1):
                yield "length_or_mode", m, 0, data[:n], None
        stream = bytes.fromhex("010093001000ffffffff13010000")
        for data in (
            stream,
            word(0x13) + stream,
            word(0x13) * 4,
            word(0x13) + b"\x03",
            word(0x13) + b"\x05",
        ):
            for flags in (2, 6):
                yield "stream", m, flags, data, None


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "riscv")
    p.set_defaults(strict_raw=True)
    raise SystemExit(not compare(p.parse_args(), "riscv", cases, FIELDS))
