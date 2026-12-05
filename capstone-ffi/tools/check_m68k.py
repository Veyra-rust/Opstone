#!/usr/bin/env python3
"""Compare Motorola 68K primary words, profiles, extension words and both public disassembly APIs."""
import argparse
import json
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
        for s in ("0cfc00000000", "0efc00000000", "f2800000", "4e7a0801"):
            yield "constrained", mode, 0, bytes.fromhex(s), None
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
        if mode == 13:
            # Exercise the CP condition bits in both the opcode and extension,
            # plus independent source/destination/address selectors for FP operations.
            for head in (
                0xF200,
                0xF201,
                0xF210,
                0xF220,
                0xF230,
                0xF238,
                0xF23C,
                0xF240,
                0xF248,
                0xF27A,
                0xF27B,
                0xF27C,
            ):
                for ext in range(128):
                    for high in (0, 0x4400, 0x5400, 0x5C00):
                        yield "extension_ids", mode, 0, (
                            head.to_bytes(2, "big")
                            + (ext | high).to_bytes(2, "big")
                            + bytes.fromhex("123456789abcdef080000003")
                        ), None
            for bits in range(64):
                for base in (0xF280, 0xF2C0):
                    yield "extension_ids", mode, 0, (base | bits).to_bytes(
                        2, "big"
                    ) + bytes.fromhex("12345678"), None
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


def reachable_ids():
    """Audit final instruction ID assignments in the pinned decoder."""
    src = WORK / "upstream"
    header = (
        (src / "include/capstone/m68k.h")
        .read_text()
        .split("typedef enum m68k_insn {", 1)[1]
        .split("}", 1)[0]
    )
    names = re.findall(r"M68K_INS_(\w+)", header)
    assert names[0] == "INVALID" and names[-1] == "ENDING"
    by_name = {name: i for i, name in enumerate(names[:-1])}
    arch = src / "arch/M68K"
    source = re.sub(
        r"//[^\n]*|/\*.*?\*/", "", (arch / "M68KDisassembler.c").read_text(), flags=re.S
    )
    selectors = re.findall(
        r"\{ (d\w+), 0x\w+, 0x\w+ \}", (arch / "M68KInstructionTable.inc").read_text()
    )
    assert len(selectors) == 65536
    reachable = {by_name[x] for x in re.findall(r"M68K_INS_(\w+)", source)}
    # Condition 1 goes to a distinct primary handler, bypassing the DBF table slot.
    assert all(
        (i >> 8) & 15 != 1
        for i, handler in enumerate(selectors)
        if handler == "d68000_dbcc"
    )
    reachable.remove(by_name["DBF"])
    # FBcc/FDBcc do their ID arithmetic before build_init_op overwrites it.
    # FScc/FTRAPcc do it afterwards, with the reference's (non-contiguous) mask.
    for base in ("FSF", "FTRAPF"):
        reachable.update(by_name[base] + (condition & 0x2F) for condition in range(64))
    for base in ("CINVL", "CPUSHL"):
        reachable.update(by_name[base] + scope for scope in range(3))
    # Bits 0..6 completely determine the arithmetic-operation ID in CPGEN.
    # MOVEM/MOVECR early returns were included with the literal IDs above.
    fp = {
        int(code, 16): by_name[name]
        for code, name in re.findall(
            r"case 0x(\w+): MCInst_setOpcode\(info->inst, M68K_INS_(\w+)\)", source
        )
    }
    assert len(fp) == 37 and source.count("info->inst->Opcode +=") == 9
    for code in range(128):
        double = bool(code & 4)
        precision = bool(code & 64)
        op = code & 63
        if precision:
            op &= ~4
        reachable.add(fp.get(op, 0) + (1 + int(double) if precision else 0))
    reachable.discard(0)
    return reachable, names[1:-1]


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--output", type=Path, default=WORK / "m68k")
    p.add_argument("--quick", action="store_true")
    p.set_defaults(strict_raw=True)
    args = p.parse_args()
    ok = compare(
        args, "m68k", lambda: cases(args.quick), FIELDS, collect_witnesses=True
    )
    if not args.quick:
        reachable, names = reachable_ids()
        witnesses = {
            int(i) for i in json.loads((args.output / "witnesses.json").read_text())
        }
        missing = sorted(reachable - witnesses)
        unexpected = sorted(witnesses - reachable)
        inventory = {
            "reachable": len(reachable),
            "witnessed": len(witnesses),
            "missing": missing,
            "unexpected": unexpected,
            "header_only": [n for i, n in enumerate(names, 1) if i not in reachable],
        }
        (args.output / "id_coverage.json").write_text(
            json.dumps(inventory, indent=2) + "\n"
        )
        print(
            f"{len(witnesses)} witnessed IDs, {len(reachable)} reachable IDs, {len(names)-len(reachable)} additional header IDs"
        )
        ok &= not (missing or unexpected)
    raise SystemExit(not ok)
