#!/usr/bin/env python3
"""Measure BPF, RISC-V and EVM using the same verified streams in both engines."""
import argparse
import os
from pathlib import Path
import sys

from iterator_benchmark import ROOT, WORK, measure


def main():
    p = argparse.ArgumentParser(description=__doc__)
    modes = ("bpfel", "cbpf", "rv32c", "rv64c", "evm")
    p.add_argument("--mode", action="append", choices=modes)
    p.add_argument("--rounds", type=int, default=4000)
    p.add_argument("--samples", type=int, default=5)
    args = p.parse_args()
    if min(args.rounds, args.samples) < 1:
        p.error("rounds and samples must be positive")
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    ref = (WORK / "reference").resolve()
    os.environ["LIBCAPSTONE_PATH"] = str(ref)
    import capstone as cs
    assert Path(cs._cs._name).resolve().parent == ref

    profiles = {
        "bpfel": (cs.CS_ARCH_BPF, cs.CS_MODE_BPF_EXTENDED),
        "cbpf": (cs.CS_ARCH_BPF, cs.CS_MODE_BPF_CLASSIC),
        "rv32c": (cs.CS_ARCH_RISCV, cs.CS_MODE_RISCV32 | cs.CS_MODE_RISCVC),
        "rv64c": (cs.CS_ARCH_RISCV, cs.CS_MODE_RISCV64 | cs.CS_MODE_RISCVC),
        "evm": (cs.CS_ARCH_EVM, 0),
    }
    for mode in args.mode or modes:
        arch, flags = profiles[mode]
        engine = cs.Cs(arch, flags)
        engine.detail = True
        if mode == "cbpf":
            fixture = WORK / "upstream/suite/MC/BPF/classic-all.cs"
            rows = (line.partition(" = ")[0] for line in fixture.read_text().splitlines()
                    if line.startswith("0x"))
            data = b"".join(bytes(int(token, 16) for token in row.split(",")) for row in rows)
        elif mode == "evm":
            # The release C record retains at most 24 bytes of a long PUSH.
            # Keep the full encoded word and verify positions in the stream.
            data = bytearray()
            for op in range(256):
                width = op - 0x5f if 0x60 <= op <= 0x7f else 0
                encoded = bytes([op, *range(1, width + 1)])
                if next(engine.disasm(encoded, 0x1000, 1), None) is not None:
                    data.extend(encoded)
            data = bytes(data)
        else:
            data = bytes.fromhex((ROOT / f"tests/reference/modes/{mode}.hex").read_text())

        offset = count = 0
        for i in engine.disasm(data, 0x1000):
            if i.address != 0x1000 + offset:
                raise ValueError(f"{mode}: incorrect reference cursor at byte {offset}")
            op = data[offset]
            if mode == "evm" and 0x60 <= op <= 0x7f:
                offset += 1 + (op - 0x5f)
            else:
                offset += i.size
            count += 1
        if not count or offset != len(data):
            raise ValueError(f"{mode}: reference stopped at byte {offset} of {len(data)}")
        measure(mode, arch, data, count, args.rounds, args.samples, mode_bits=flags)


if __name__ == "__main__":
    main()
