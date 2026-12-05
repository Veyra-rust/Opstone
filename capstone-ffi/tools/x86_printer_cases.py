"""x86 release fixture, decode-table-context and seeded custom printer inputs."""

from pathlib import Path
from random import Random
import sys

ROOT = Path(__file__).resolve().parents[2]


def cases():
    sys.path.insert(0, str(ROOT / "tools/modes"))
    from check_x86_coverage import candidates

    samples = {n: set() for n in (16, 32, 64)}
    for path in sorted((ROOT / "target/stable-abi/upstream/suite/MC/X86").glob("*.cs")):
        lines = path.read_text().splitlines()
        mode = next(n for n in samples if f"CS_MODE_{n}" in lines[0])
        for line in lines[1:]:
            if line.strip() and not line.strip().startswith(("#", "//")):
                samples[mode].add(
                    bytes(int(x, 0) for x in line.split("=")[0].strip().split(","))
                )
    _, contexts = candidates()
    for row in contexts:
        for mode in (16, 32) if row[0] == 32 else (64,):
            samples[mode].add(row[1:])
    rng = Random(0x86509)
    for bits, data in samples.items():
        data.update(rng.randbytes(15) for _ in range(4096))
        data.update(
            bytes.fromhex(s)
            for s in (
                "48b80000000000000080",
                "81e00a000000",
                "f2f00104c5ffffffff",
                "f3a4",
                "3eff20",
                "a10000000000000000",
                "d100",
                "f2f3f090",
            )
        )
        # Exercise each magnitude threshold and both signs for register/memory
        # destinations, a standalone immediate, and a two-immediate opcode.
        for v in (0, 1, 9, 10, 15, 16, 127, 128, 129, 246, 247, 255):
            data.update(
                prefix + bytes([v])
                for prefix in (
                    b"\x6a",
                    b"\x83\xc0",
                    b"\x83\x24\x08",
                    b"\xf6\x08",
                    b"\xc8\x00\x80",
                )
            )
        data.update(
            bytes.fromhex(text)
            for text in ("42c5555501", "48ca8dfc", "f2f03eff20", "a00000000000000080")
        )
        for b in sorted(data):
            for syntax in (0, 2, 4):
                yield 3, bits // 8, syntax, b
    for mask in (0, 6, 10, 12, 14):
        controls = ["6c", "6d", "4875a2", "477bafe3", "f2a6", "0f22c1", "e8feffffff"]
        if mask == 0:
            controls.append("a00000000000000080")
        for text in controls:
            for syntax in (0, 2, 4):
                yield 3, mask, syntax, bytes.fromhex(text)
