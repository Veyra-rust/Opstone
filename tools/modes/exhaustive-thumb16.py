#!/usr/bin/env python3
"""Check every narrow Thumb encoding against the pinned default-profile decoder."""
import argparse
import json
from pathlib import Path
import subprocess

from differential import ROOT, load_capstone


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    parser.add_argument("--build", type=Path, default=ROOT / "target/reference-modes")
    parser.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/modes_probe"
    )
    args = parser.parse_args()
    cs = load_capstone(args.reference.resolve(), args.build)
    pc = 0x1000
    # Prefixes 11101, 11110 and 11111 start 32-bit encodings.
    end = 0xE800
    mismatches = 0
    accepted = 0
    for start in range(0, end, 2048):
        words = range(start, min(start + 2048, end))
        data = [word.to_bytes(2, "little") for word in words]
        requests = "".join(f"one thumb {pc:x} {raw.hex()}\n" for raw in data)
        lines = subprocess.check_output(
            [args.probe], input=requests, text=True
        ).splitlines()
        if len(lines) != len(words):
            raise RuntimeError("probe output count differs from input count")
        for word, raw, line in zip(words, data, lines):
            # A fresh handle prevents a decoded IT instruction from predicating
            # an unrelated input in a later Capstone call.
            handle = cs.Cs(cs.CS_ARCH_ARM, cs.CS_MODE_THUMB)
            want = next(handle.disasm(raw, pc, count=1), None)
            expected = "invalid"
            if want is not None:
                accepted += 1
                expected = (
                    want.id,
                    want.size,
                    f"{want.mnemonic} {want.op_str}".rstrip(),
                )
            result = json.loads(line)
            actual = (
                result.get("error")
                if "error" in result
                else (result["id"], result["size"], result["text"])
            )
            if actual != expected:
                mismatches += 1
                if mismatches <= 10:
                    print(f"{word:04x}  Capstone {expected!r}  Opstone {actual!r}")
    print(
        f"{end:,} halfwords, {accepted:,} accepted, {end-accepted:,} rejected, {mismatches:,} mismatches"
    )
    raise SystemExit(bool(mismatches))


if __name__ == "__main__":
    main()
