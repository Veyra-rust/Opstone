#!/usr/bin/env python3
"""Compare Motorola 68K primary words, profiles, extension words and both public disassembly APIs."""
import argparse
import re
from pathlib import Path
from stream_corpus import WORK, compare

FIELDS = (
    "id",
    "size",
    "address",
    "mnemonic",
    "operand_text",
    "bytes",
    "name",
    "groups",
    "reads",
    "writes",
    "operand_size",
    "operands",
    "queries",
)


def streams():
    for name in ("test_m68k", "test_basic"):
        text = (WORK / "upstream/tests" / (name + ".c")).read_text()
        yield bytes.fromhex(
            re.search(r'^#define M68K_CODE "([^"]+)"', text, re.M)[1].replace("\\x", "")
        )


def cases(quick=False):
    table = re.findall(
        r"\{ (d\w+), (0x\w+), (0x\w+) \}",
        (WORK / "upstream/arch/M68K/M68KInstructionTable.inc").read_text(),
    )
    examples = {}
    for word, (recipe, mask, expected) in enumerate(table):
        examples.setdefault(recipe, (word, int(mask, 0), int(expected, 0)))
    for mode in range(16):
        # CAS2 checks the mask on two different extension words; FNOP needs
        # an exact zero extension, separately from the conditional coprocessor form.
        for s in ('0cfc00000000','0efc00000000','f2800000','4e7a0801'):
            yield 'constrained',mode,0,bytes.fromhex(s),None
        for stream in streams():
            for offset in range(0, len(stream), 2):
                part = stream[offset : offset + 24]
                for n in (1, 2, 3, 5, len(part)):
                    yield "client_windows", mode, 0, part[:n], None
            for n in range(25):
                yield "client_streams", mode, 6, stream[:n], None
        for word, mask, expected in examples.values():
            for ext in (0, 0x1234, 0x3753, 0xFFFF, 0x8057):
                tail = ((ext & ~mask) | expected).to_bytes(2, "big") + bytes.fromhex(
                    "123456799ffff1270314f200cd3412345678"
                )
                yield "handlers", mode, 0, word.to_bytes(2, "big") + tail, None
        if quick:
            continue
        if mode == 13:
            # The coprocessor extension independently selects FP instructions/aliases.
            for name, (word, _, _) in examples.items():
                if name in (
                    "d68020_cpgen",
                    "d68020_cpscc",
                    "d68020_cpdbcc",
                    "d68020_cptrapcc_0",
                    "d68020_cptrapcc_16",
                    "d68020_cptrapcc_32",
                ):
                    ext_range = range(65536) if name == "d68020_cpgen" else range(64)
                    for ext in ext_range:
                        yield "coprocessor", mode, 0, word.to_bytes(
                            2, "big"
                        ) + ext.to_bytes(2, "big") + bytes.fromhex(
                            "4242c37842f1810100000000"
                        ), None
        for word, (_, mask, expected) in enumerate(table):
            second = ((word * 137 + 20791) & ~int(mask, 0) & 65535) | int(expected, 0)
            data = (
                word.to_bytes(2, "big")
                + second.to_bytes(2, "big")
                + bytes.fromhex("2327765adede8785432168cc5a55f0f0")
            )
            yield "all_primary", mode, 0, data, None
        # Addressing mode (index extension) and FPU selectors use independent extension words.
        for word in (0x2030, 0x203B, 0xF200, 0xF23C, 0x0ED0, 0x48E7):
            for ext in range(0, 65536, 53):
                yield "extensions", mode, 0, word.to_bytes(2, "big") + ext.to_bytes(
                    2, "big"
                ) + bytes.fromhex("800000018000000100000078"), None


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "m68k")
    p.add_argument("--quick", action="store_true")
    p.set_defaults(strict_raw=True)
    args = p.parse_args()
    raise SystemExit(not compare(args, "m68k", lambda: cases(args.quick), FIELDS))
