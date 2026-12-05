#!/usr/bin/env python3
"""Compare all narrow SuperH selectors, SH2A fields and DSP packet selectors."""
import argparse
from pathlib import Path
from random import Random
import re
from stream_corpus import WORK, compare

MODES = (
    0,
    2,
    4,
    8,
    16,
    32,
    66,
    68,
    80,
    96,
    130,
    136,
    160,
    224,
    0x80000000,
    0x80000004,
    0x80000044,
    0x80000050,
    0x800000A0,
    0x80000088,
)
FIELDS = (
    "id",
    "size",
    "pc",
    "mnemonic",
    "op_str",
    "bytes",
    "name",
    "groups",
    "reads",
    "writes",
    "register_access",
    "detail",
    "operands",
    "operand_queries",
)


def corpus(quick=False):
    clients = (WORK / "upstream/tests/test_sh.c").read_text().replace("\\\n", "")
    for mode, name in ((9, "SH4A"), (16, "SH2A")):
        sample = bytes(
            int(h, 16)
            for h in re.findall(
                r"\\x([0-9a-f]{1,2})",
                re.search(r"#define " + name + r'_CODE\s+((?:"[^"]*"\s*)+)', clients)[
                    1
                ],
            )
        )
        for n in range(0, len(sample), 2):
            yield "client", mode, 2, sample[n : n + 32], None
    for m, mode in enumerate(MODES):
        order = "big" if mode >> 31 else "little"
        rng = Random(0x50109 + m)

        def half(w):
            return w.to_bytes(2, order)

        for w in range(0, 65536, 97 if quick else 1):
            yield "halfword", m, 0, half(w), None
        if mode & 4:
            for n in range(200 if quick else 4000):
                # Exercise every valid SH2A long format without invoking undefined
                # upstream fallback table accesses on reserved 32-bit selectors.
                low = rng.randrange(65536)
                if n % 2:
                    high = (
                        0x3001
                        | rng.randrange(16) << 8
                        | rng.randrange(16) << 4
                        | rng.randrange(2) << 3
                    )
                    if (
                        high & 8 and low >> 12 not in (0, 1, 2, 3, 4, 5, 6, 11, 12, 13)
                    ) or (
                        not high & 8
                        and (
                            low >> 14 == 3 or (low >> 14 == 2 and (low >> 12 & 3) >= 2)
                        )
                    ):
                        continue
                else:
                    high = (
                        rng.randrange(16) << 8
                        | rng.randrange(16) << 4
                        | rng.randrange(2)
                    )
                low_bytes = low.to_bytes(2, "big")
                for tail in (low_bytes[:1], low_bytes):
                    yield "sh2a", m, 0, half(high) + tail, None
        if mode & 128:
            for word in range(0, 65536, 83 if quick else 1):
                lead = 0xF800 | rng.randrange(1024)
                yield "dsp_packet", m, 0, half(lead) + half(word), None
        for flags in (0, 2, 6, 8):
            for data in (
                b"",
                b"\x12",
                half(0xFFFF),
                half(0xF800),
                half(0xF800) + b"\x12",
                half(0x0009) * 4,
                half(0xFFFF) + half(0x0009),
            ):
                yield "cursor", m, flags, data, None


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "sh")
    p.add_argument("--quick", action="store_true")
    p.set_defaults(strict_raw=True)
    args = p.parse_args()
    raise SystemExit(not compare(args, "sh", lambda: corpus(args.quick), FIELDS))
