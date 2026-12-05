#!/usr/bin/env python3
"""Compile the shared C workload to wasm32 and extract instruction bytes per function."""
import argparse
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def leb(data, pos):
    value = 0
    for shift in range(0, 35, 7):
        byte = data[pos]
        value |= (byte & 127) << shift
        pos += 1
        if byte < 128:
            return value, pos
    raise ValueError("invalid object length")


def functions(module):
    if module[:8] != b"\0asm\x01\0\0\0":
        raise ValueError("expected a WebAssembly v1 object")
    pos = 8
    while pos < len(module):
        section = module[pos]
        size, pos = leb(module, pos + 1)
        end = pos + size
        if end > len(module):
            raise ValueError("incomplete section")
        if section == 10:
            count, pos = leb(module, pos)
            for _ in range(count):
                body_size, pos = leb(module, pos)
                body_end = pos + body_size
                groups, pos = leb(module, pos)
                for _ in range(groups):
                    _, pos = leb(module, pos)
                    pos += 1  # value type of the declared locals
                if pos >= body_end or body_end > end or module[body_end - 1] != 0x0B:
                    raise ValueError("invalid function body")
                yield module[pos:body_end]
                pos = body_end
            if pos != end:
                raise ValueError("trailing bytes in code section")
            return
        pos = end
    raise ValueError("no code section")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--cc", default="clang")
    p.add_argument(
        "--output", type=Path, default=ROOT / "tests/reference/modes/wasm.hex"
    )
    a = p.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        obj = Path(tmp) / "workload.o"
        subprocess.run(
            [
                a.cc,
                "-target",
                "wasm32-unknown-unknown",
                "-O2",
                "-ffreestanding",
                "-fno-unroll-loops",
                "-c",
                ROOT / "tests/reference/modes/workload.c",
                "-o",
                obj,
            ],
            check=True,
        )
        a.output.write_text(
            "".join(f.hex() + "\n" for f in functions(obj.read_bytes()))
        )
