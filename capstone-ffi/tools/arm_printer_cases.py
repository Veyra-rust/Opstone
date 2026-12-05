"""Stable ARM and Thumb records used for the custom C printer differential."""

import re
from stream_corpus import WORK


def fixtures():
    for path in sorted((WORK / "upstream/suite/MC/ARM").glob("*.cs")):
        lines = path.read_text().splitlines()
        flags = lines[0].split(",")[1]
        mode = sum(
            bit
            for n, bit in (("THUMB", 16), ("MCLASS", 32), ("V8", 64))
            if "CS_MODE_" + n in flags
        )
        for line in lines[1:]:
            if not line.startswith("0x"):
                continue
            data = bytes(
                int(n, 16) for n in re.split("[,\\s]+", line.split("=")[0].strip())
            )
            yield mode, data


def cases():
    for mode, b in fixtures():
        unit = 2 if mode & 16 else 4
        for ep in (0, 1):
            word = (
                b
                if not ep
                else b"".join(b[n : n + unit][::-1] for n in range(0, len(b), unit))
            )
            for syntax in (0, 3):
                yield 0, mode | (ep << 31), syntax, word
