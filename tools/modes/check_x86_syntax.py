#!/usr/bin/env python3
"""Compare Intel and AT&T views on the pinned x86 fixtures and seeded input."""
import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import random
import subprocess
import sys

from differential import (
    ROOT,
    diff,
    handle,
    load_capstone,
    oracle_record,
    sources,
    rejected,
)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    p.add_argument("--build", type=Path, default=ROOT / "target/reference-modes")
    p.add_argument(
        "--stable",
        action="store_true",
        help="compare 5.0.9 text/status/size, using target/stable-abi",
    )
    p.add_argument("--output", type=Path, default=ROOT / "target/x86-syntax")
    p.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/modes_probe"
    )
    p.add_argument("--random-count", type=int, default=1000)
    p.add_argument(
        "--all-uids",
        action="store_true",
        help="exercise generated opcode contexts and ModR/M alternatives",
    )
    p.add_argument("--strict", action="store_true")
    args = p.parse_args()
    if args.stable:
        stable = ROOT / "target/stable-abi"
        sys.dont_write_bytecode = True
        sys.path.insert(0, str(stable / "upstream/bindings/python"))
        os.environ["LIBCAPSTONE_PATH"] = str(stable / "reference")
        import capstone as cs

        assert Path(cs._cs._name).resolve().parent == (stable / "reference").resolve()
        assert (
            subprocess.check_output(
                ["git", "-C", args.reference, "rev-parse", "5.0.9^{commit}"], text=True
            ).strip()
            == "022575848782a4801fd150fdbc927effcbca0864"
        )
    else:
        cs = load_capstone(args.reference, args.build)
    corpus = defaultdict(dict)
    fixture_engines = {mode: handle(cs, mode, ()) for mode in ("x16", "x32", "x64")}
    for sample in sources(args.reference, Counter(), 0):
        if sample.mode and sample.mode.startswith("x"):
            corpus[sample.mode][sample.address, sample.data] = sample.source
            consumed = 0
            for insn in fixture_engines[sample.mode].disasm(
                sample.data, sample.address
            ):
                corpus[sample.mode][insn.address, bytes(insn.bytes)] = sample.source
                consumed += insn.size
            if 0 < consumed < len(sample.data):
                corpus[sample.mode][
                    sample.address + consumed, sample.data[consumed:]
                ] = sample.source
    rng = random.Random(0x16A77)
    seed_prefixes = [
        "",
        "",
        "",
        "f3",
        "66",
        "67",
        "6667",
        "0f",
        "660f",
        "f30f",
        "0f38",
        "0f3a",
        "c5",
        "c4",
        "62",
        "8f",
    ]
    for mode in ("x16", "x32", "x64"):
        for _ in range(args.random_count):
            start = bytes.fromhex(rng.choice(seed_prefixes))
            corpus[mode][0x1FFF8, start + rng.randbytes(15 - len(start))] = "sampled"
    if args.all_uids:
        from check_x86_coverage import candidates

        _, rows = candidates()
        for row in rows:
            for mode in ("x16", "x32") if row[0] == 32 else ("x64",):
                corpus[mode].setdefault((0x1000, row[1:]), "context")
    args.output.mkdir(parents=True, exist_ok=True)
    stats = defaultdict(Counter)
    fields = defaultdict(Counter)
    with (args.output / "mismatches.jsonl").open("w") as log:
        for mode, entries in sorted(corpus.items()):
            for att in (False, True):
                name = mode + ("+att" if att else "")
                h = handle(cs, mode, ())
                h.syntax = cs.CS_OPT_SYNTAX_ATT if att else cs.CS_OPT_SYNTAX_INTEL
                inputs = list(entries)
                for start in range(0, len(inputs), 1024):
                    batch = inputs[start : start + 1024]
                    rows = "".join(
                        f"one {name} {pc:x} {data.hex() or '-'}\n" for pc, data in batch
                    )
                    answers = subprocess.check_output(
                        [args.probe], input=rows, text=True
                    ).splitlines()
                    assert len(batch) == len(answers)
                    for (pc, data), got in zip(batch, map(json.loads, answers)):
                        i = next(h.disasm(data, pc, 1), None)
                        if i is None:
                            want = rejected(data, mode, h, pc)
                            failures = diff(want, got)
                        elif args.stable:
                            want = {
                                "text": (i.mnemonic + " " + i.op_str).rstrip(),
                                "size": i.size,
                            }
                            failures = [k for k, v in want.items() if got.get(k) != v]
                        else:
                            want = oracle_record(cs, i, mode)
                            failures = diff(want, got)
                            encoding = {
                                k: getattr(i, k)
                                for k in (
                                    "prefix",
                                    "opcode",
                                    "rex",
                                    "modrm",
                                    "sib",
                                    "sib_scale",
                                    "disp",
                                    "modrm_offset",
                                    "disp_offset",
                                    "disp_size",
                                    "imm_offset",
                                    "imm_size",
                                    "eflags",
                                    "avx_cc",
                                    "xop_cc",
                                )
                            }
                            for key in ("sib_base", "sib_index"):
                                reg = getattr(i, key)
                                encoding[key] = i.reg_name(reg) if reg else None
                            want["encoding"] = encoding
                            failures += [
                                "encoding." + k
                                for k, v in encoding.items()
                                if got.get("encoding", {}).get(k) != v
                            ]
                        stats[name].update(
                            records=1,
                            decoded=int(i is not None),
                            exact=int(not failures),
                        )
                        if failures:
                            fields[name].update(failures)
                            print(
                                json.dumps(
                                    dict(
                                        mode=name,
                                        data=data.hex(),
                                        address=pc,
                                        source=entries[pc, data],
                                        fields=failures,
                                        want=want,
                                        got=got,
                                    )
                                ),
                                file=log,
                            )
    report = {"counts": stats, "mismatch_fields": fields}
    (args.output / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))
    if args.strict and fields:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
