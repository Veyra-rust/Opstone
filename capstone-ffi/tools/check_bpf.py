#!/usr/bin/env python3
"""Exercise both public C entry points on BPF fixtures and encoding spaces."""
import argparse
from pathlib import Path
from stream_corpus import WORK, compare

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


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "bpf")
    p.add_argument(
        "--strict-raw",
        action="store_true",
        help="also require identical unassigned access bytes on nonregister operands",
    )
    raise SystemExit(
        not compare(p.parse_args(), "bpf", cases, FIELDS, {"nonregister_access"})
    )
