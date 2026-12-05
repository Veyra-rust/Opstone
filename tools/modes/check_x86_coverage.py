#!/usr/bin/env python3
"""Select one example for each discoverable x86 decoder UID and compare its public record.

Enumerate opcode contexts and ModR/M alternatives from Opstone's generated tables,
then obtain actual internal UIDs from the independently built Capstone decoder.
No fixtures or output cache are used. Test records use Intel syntax at address 0x1000.
"""
import argparse
from collections import Counter
import json
from pathlib import Path
import re
import random
import struct
import subprocess
import tempfile

from differential import ROOT, diff, handle, load_capstone, oracle_record

RAW_PROBE = r"""
#include <stdio.h>
#include "arch/X86/X86DisassemblerDecoder.h"

static int read_byte(const struct reader_info *r, uint8_t *v, uint64_t a) {
    if (a >= r->size) return -1;
    *v = r->code[a];
    return 0;
}

int main(void) {
    uint8_t data[16];
    while (fread(data, 1, sizeof(data), stdin) == sizeof(data)) {
        struct InternalInstruction i = {0};
        struct reader_info r = {data + 1, 15, 0};
        unsigned uid = decodeInstruction(&i, read_byte, &r, 0,
            data[0] == 64 ? CS_MODE_64 : CS_MODE_32) ? 0 : i.instructionID;
        putchar(uid & 255);
        putchar(uid >> 8);
    }
    return ferror(stdin) || ferror(stdout);
}
"""


def prefixes():
    """Yield (mode, map, attribute mask, leading bytes) with vvvv zero."""
    for mode in (32, 64):
        long = int(mode == 64)
        for w in range(long + 1):
            for size in (0, 1):
                for addr in (0, 1):
                    for rep, rattr in ((b"", 0), (b"\xf2", 4), (b"\xf3", 2)):
                        prefix = b"\x67" * addr + b"\x66" * size + rep + b"\x48" * w
                        for m, esc in enumerate(
                            (b"", b"\x0f", b"\x0f\x38", b"\x0f\x3a")
                        ):
                            yield mode, m, long | w * 8 | size * 16 | addr * 32 | rattr, prefix + esc
            for pp, attr in enumerate((0, 16, 2, 4)):
                for m, code in ((1, 1), (2, 2), (3, 3), (4, 8), (5, 9), (6, 10)):
                    for length in range(2):
                        p = bytes(
                            (
                                0xC4 if m < 4 else 0x8F,
                                0xE0 | code,
                                w * 128 | 0x78 | length * 4 | pp,
                            )
                        )
                        yield mode, m, long | w * 8 | attr | 64 | length * 128, p
                for m in (1, 2, 3):
                    for ll in range(4):
                        for mask, zero in ((0, 0), (1, 0), (1, 1)):
                            for b in (0, 1):
                                p = bytes(
                                    (
                                        0x62,
                                        0xF0 | m,
                                        w * 128 | 0x7C | pp,
                                        zero * 128 | ll * 32 | b * 16 | 8 | mask,
                                    )
                                )
                                yield mode, m, long | w * 8 | attr | 256 | ll * 512 | mask * 2048 | zero * 4096 | b * 8192, p


def candidates():
    """Use a few distinct context/mode representatives per UID for C validation."""
    folder = ROOT / "src/x86"
    data = (folder / "lookup.bin").read_bytes()
    offsets = {
        k: int(n)
        for k, n in re.findall(
            r"const (\w+): usize = (\d+);", (folder / "lookup.rs").read_text()
        )
    }
    word = lambda i: struct.unpack_from("<H", data, i)[0]
    pages = set()
    by_uid = {}
    for mode, m, attr, prefix in prefixes():
        ctx = data[offsets["CONTEXT"] + attr]
        page = word(offsets["PAGES"] + 2 * (m * offsets["CONTEXT_COUNT"] + ctx))
        key = mode, m, page
        if not page or key in pages:
            continue
        pages.add(key)
        for opcode in range(256):
            at = offsets["DECISIONS"] + (page * 256 + opcode) * 3
            kind, start = struct.unpack_from("<BH", data, at)
            if not start and not kind:
                continue
            if kind == 0:
                fields = [(0, 0x44), (0, 0xC0)]
            elif kind == 1:
                fields = [(0, 0x44), (1, 0xC0)]
            elif kind == 2:
                fields = [(i, (i << 3) | 0x44) for i in range(8)] + [
                    (8 + i, 0xC0 + i) for i in range(64)
                ]
            elif kind == 3:
                fields = [(i, (i << 3) | 0x44) for i in range(8)] + [
                    (8 + i, 0xC0 + (i << 3)) for i in range(8)
                ]
            else:
                fields = [(i, i) for i in range(256)]
            for offset, modrm in fields:
                uid = word(offsets["UIDS"] + 2 * (start + offset))
                if not uid:
                    continue
                k = uid, mode
                found = by_uid.setdefault(k, [])
                if len(found) >= 4:
                    continue
                # SIB uses eax/rax as index and esp/rsp as base. Supply enough
                # trailing bytes for the displacement and immediate, if required.
                sample = (prefix + bytes((opcode, modrm, 0x04, 1))).ljust(15, b"\x00")
                if sample not in found:
                    found.append(sample)
    rows = sorted(
        set(
            bytes([mode]) + sample
            for (_, mode), examples in by_uid.items()
            for sample in examples
        )
    )
    # 3DNow!'s selector follows its ModR/M. Explore the full selector byte.
    rows.extend(
        bytes([mode, 0x0F, 0x0F, modrm, i]).ljust(16, b"\x00")
        for mode in (32, 64)
        for modrm in (0xC1, 0x01)
        for i in range(256)
    )
    uids = data[offsets["UIDS"] : offsets["FLAGS"]]
    expected = {n for (n,) in struct.iter_unpack("<H", uids) if n}
    return expected, rows


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    p.add_argument("--build", type=Path, default=ROOT / "target/reference-modes")
    p.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/modes_probe"
    )
    p.add_argument("--output", type=Path, default=ROOT / "target/x86-coverage")
    p.add_argument(
        "--random-count",
        type=int,
        default=0,
        help="additional seeded 15-byte windows per mode",
    )
    p.add_argument(
        "--strict",
        action="store_true",
        help="fail if any compared public record differs",
    )
    args = p.parse_args()
    cs = load_capstone(args.reference, args.build)
    expected, rows = candidates()
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / "probe.c"
        exe = Path(tmp) / "probe"
        src.write_text(RAW_PROBE)
        subprocess.run(
            [
                "cc",
                "-I",
                args.reference,
                "-I",
                args.reference / "include",
                src,
                args.build / "libcapstone.a",
                "-o",
                exe,
            ],
            check=True,
        )
        ids = subprocess.check_output([exe], input=b"".join(rows))
    samples = {}
    for (uid,), row in zip(struct.iter_unpack("<H", ids), rows):
        if uid:
            samples.setdefault((row[0], uid), row[1:])
    keys = list(samples)
    test_rows = [(m, uid, samples[m, uid]) for m, uid in keys]
    rng = random.Random(42)
    prefix_pool = [
        bytes.fromhex(p)
        for p in (
            "",
            "",
            "",
            "0f",
            "660f",
            "f30f",
            "67",
            "48",
            "c5",
            "c4",
            "62",
            "66f20f",
            "0f38",
            "0f3a",
            "0f0f",
            "8f",
        )
    ]
    for mode in (32, 64):
        for _ in range(args.random_count):
            prefix = rng.choice(prefix_pool)
            test_rows.append((mode, 0, prefix + rng.randbytes(15 - len(prefix))))
    args.output.mkdir(parents=True, exist_ok=True)
    engines = {m: handle(cs, "x" + str(m), []) for m in (32, 64)}
    stats = Counter()
    missing_fields = Counter()
    groups = Counter()
    with (args.output / "mismatches.jsonl").open("w") as log:
        for index in range(0, len(test_rows), 4096):
            batch = test_rows[index : index + 4096]
            requests = "".join(
                f"one x{mode} 1000 {data.hex()}\n" for mode, uid, data in batch
            )
            answers = subprocess.check_output(
                [args.probe], input=requests, text=True
            ).splitlines()
            if len(answers) != len(batch):
                raise SystemExit("probe result count mismatch")
            for (m, uid, data), got in zip(batch, map(json.loads, answers)):
                ref = next(engines[m].disasm(data, 0x1000, 1), None)
                want = (
                    oracle_record(cs, ref, "x" + str(m))
                    if ref
                    else {"error": "rejected"}
                )
                fields = diff(want, got)
                source = "uid" if uid else "sampled"
                stats[source + "_records"] += 1
                stats[source + "_decoded"] += ref is not None
                stats[source + "_exact"] += not fields
                if fields:
                    missing_fields.update(fields)
                    groups.update(want.get("_groups") or ["base"])
                    print(
                        json.dumps(
                            dict(
                                mode=m,
                                uid=uid or None,
                                data=data.hex(),
                                want=want,
                                got=got,
                                fields=fields,
                            )
                        ),
                        file=log,
                    )
    selected = {uid for _, uid in keys}
    report = dict(
        counts=stats,
        fields=missing_fields,
        groups_with_differences=groups,
        distinct_raw_uids=len(selected),
        candidate_uids_without_accepted_example=sorted(expected - selected),
    )
    (args.output / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    print(
        f'{len(keys)} mode/UID pairs, {len(selected)} distinct raw UIDs, {stats["uid_exact"]} exact public records, {len(expected-selected)} unreached candidate UIDs'
    )
    print(dict(missing_fields), dict(stats))
    if args.strict and missing_fields:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
