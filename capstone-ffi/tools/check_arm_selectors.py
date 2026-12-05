#!/usr/bin/env python3
"""Compare ARM 5.0.9 decoder leaf witnesses and the full public instruction inventory."""
import argparse
import json
from pathlib import Path
import re

from check_arm_printers import inputs
from check_arm_sweep import FIELDS
from stream_corpus import WORK, compare


PROFILES = (0, 16, 64, 80, 32, 48, 96, 112)


def controls():
    # Vary widths, indexed lane, rotation, and Q-register alignment at VCMLA.
    for base in (0xfe000800, 0xfe800800):
        for rot in range(4):
            for ext in (0, 0x20, 0x40, 0x60):
                for registers in (0, 0xd005, 0x3000f, 0x4e6004, 0x458087):
                    for profile in PROFILES:
                        yield profile, base | rot << 20 | ext | registers
    for profile in PROFILES:
        # Later floating-point and M-profile extensions overlap released
        # coprocessor, scalar and register-list encodings.
        for base in (0xfe13e8d1, 0xfe55b899, 0xed59efd5, 0xedd5cfd3, 0xecdf9a82,
                     0xfe050fc7, 0xee1aae4b, 0xee3f1f6e):
            for varying in (0, 1, 7, 0x1020, 0x20000):
                yield profile, base ^ varying
        if profile & 16:
            for shift in (0, 1, 2, 3):
                for word in (0xf1bd0600, 0xf11d0600, 0xf0b00500):
                    yield profile, word | shift << 12
            for source in (0, 13, 15):
                for high in (0, 0x8000):
                    yield profile, 0xea5d1370 | source | high
        for w in (0xfe896d2c, 0xfe896d0c, 0xfe800d0f, 0xfc50cc64, 0xfc50cc24, 0xfc50cc44):
            yield profile, w
        if profile & 16:
            # All T32 CPS mode, mask and interrupt-modification combinations.
            for v in range(2048):
                yield profile, 0xf3af8000 | v
            # Underlying halfword/literal loads and overlapping PLDW forms.
            for hi in (0xf83f, 0xf85f, 0xf8bf):
                for low in (0, 1, 0x3f, 0x40, 0x80, 0x3ff, 0x400, 0x7ff,
                            0x800, 0xbff, 0xc00, 0xcff, 0xd00, 0xfff):
                    yield profile, hi << 16 | 0xf000 | low
            for sh in range(4):
                for n in (0, 1, 4, 31):
                    for rm in (0, 13, 15):
                        yield profile, 0xea5f0f00 | sh << 4 | (n >> 2) << 12 | (n & 3) << 6 | rm
        else:
            for selector in range(256):
                for cond in (0, 14):
                    yield profile, cond << 28 | 0x0320f000 | selector
            for cond in range(16):
                for w in (0x0160006e, 0x0e2f0b90, 0x0e8f0b90, 0x0c200a00, 0x0c3f0a00):
                    yield profile, cond << 28 | w


def little_bytes(profile, word):
    if profile & 16:
        return (word >> 16).to_bytes(2, "little") + (word & 65535).to_bytes(2, "little")
    return word.to_bytes(4, "little")


def samples():
    words = dict.fromkeys(inputs(0))
    words.update(((p, little_bytes(p, w)), None) for p, w in controls())
    for profile, little in words:
        thumb = bool(profile & 16)
        step = 2 if thumb else 4
        big = b"".join(little[n:n + step][::-1] for n in range(0, len(little), step))
        for endian, data in enumerate((little, big)):
            yield "thumb" if thumb else "arm", 2 * PROFILES.index(profile) + endian, 0, data, None


def inventory(folder):
    upstream = WORK / "upstream"
    arch = upstream / "arch/ARM"
    declarations = (upstream / "bindings/python/capstone/arm_const.py").read_text()
    names = {
        name: int(value)
        for name, value in re.findall(r"^ARM_INS_(\w+) = (\d+)$", declarations, re.M)
        if name not in ("INVALID", "ENDING")
    }
    mapping = set(re.findall(r"\bARM_INS_(\w+)", (arch / "ARMMappingInsn.inc").read_text()))
    overrides = set(re.findall(r"MCInst_setOpcodePub\(MI,\s*ARM_INS_(\w+)\)",
                               (arch / "ARMInstPrinter.c").read_text()))
    emitted = mapping | overrides
    witnessed = {int(value) for value in json.loads((folder / "witnesses.json").read_text())}
    summary = json.loads((folder / "summary.json").read_text())
    reference = set(summary["decoded_ids"])
    expected = {names[name] for name in emitted}
    report = dict(declared=len(names), mapped_or_assigned=len(expected),
                  reference_observed=len(reference), full_record_matches=len(witnessed),
                  missing_reference_witness=sorted(expected - reference),
                  missing_exact_witness=sorted(expected - witnessed),
                  unexpected_reference_id=sorted(reference - expected),
                  declaration_only=sorted(names.keys() - emitted))
    text = json.dumps(report, indent=2)
    (folder / "id-coverage.json").write_text(text + "\n")
    print(text)
    return expected == reference == witnessed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=WORK / "arm-selectors")
    parser.add_argument("--reference", type=Path, default=WORK / "reference")
    args = parser.parse_args()
    args.strict_raw = True
    cases = list(samples())
    exact = compare(args, "arm_sweep", lambda: iter(cases), FIELDS, collect_witnesses=True)
    covered = inventory(args.output)
    return int(not (exact and covered))


if __name__ == "__main__":
    raise SystemExit(main())
