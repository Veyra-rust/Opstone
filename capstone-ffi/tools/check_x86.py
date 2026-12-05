#!/usr/bin/env python3
"""Compare complete x86 records through the released Capstone 5.0.9 C ABI."""
import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"
sys.path.insert(0, str(ROOT / "tools/modes"))


def cases(random_count, contexts):
    from differential import sources

    samples = defaultdict(dict)
    for s in sources(ROOT.parent / "capstone", Counter(), 0):
        if s.mode and s.mode.startswith("x"):
            samples[int(s.mode[1:])][s.address, s.data] = s.source
    for path in sorted((WORK / "upstream/suite/MC/X86").glob("*.cs")):
        lines = path.read_text().splitlines()
        mode = next(m for m in (16, 32, 64) if f"CS_MODE_{m}" in lines[0])
        for line in lines[1:]:
            if line.strip() and not line.strip().startswith(("#", "//")):
                data = bytes(int(x, 0) for x in line.split("=")[0].strip().split(","))
                samples[mode][0, data] = "stable-fixture"
    for mode in (16, 32, 64):
        for h in (
            "0fb9",
            "0fff",
            "0fb9407f",
            "0f0d20",
            "66e9feff0000",
            "67e3ff",
            "f0f30100",
            "f38608",
            "f38800",
            "8ec8",
            "62c1fd087e6caa20",
            "4883c4f0",
            "62f16cd95808",
            "66f20f58c1",
            "2e488b00",
        ):
            samples[mode][0xFFFD, bytes.fromhex(h)] = "focused"
    if contexts:
        from check_x86_coverage import candidates

        _, rows = candidates()
        for row in rows:
            for m in (16, 32) if row[0] == 32 else (64,):
                samples[m].setdefault((0x1000, row[1:]), "context")
    rng = random.Random(0x509)
    for m in (16, 32, 64):
        for _ in range(random_count):
            prefix = bytes.fromhex(
                rng.choice(
                    [
                        "",
                        "",
                        "66",
                        "67",
                        "0f",
                        "f20f",
                        "f30f",
                        "660f",
                        "0f3a",
                        "0f38",
                        "62",
                        "c4",
                        "c5",
                        "f2",
                        "f3",
                    ]
                )
            )
            samples[m][0x1FFF9, prefix + rng.randbytes(15 - len(prefix))] = "sampled"
    return samples


def reader(directory, samples):
    os.environ["LIBCAPSTONE_PATH"] = str(directory.resolve())
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(WORK / "upstream/bindings/python"))
    import capstone as cs

    assert Path(cs._cs._name).resolve().parent == directory.resolve()
    handles = {}
    for s in samples:
        bits, syntax, addr, data, unsigned = s
        key = bits, syntax
        if key not in handles:
            h = cs.Cs(cs.CS_ARCH_X86, getattr(cs, f"CS_MODE_{bits}"))
            h.detail = True
            h.syntax = syntax
            h.imm_unsigned = unsigned
            handles[key] = h
        i = next(handles[key].disasm(bytes.fromhex(data), addr, 1), None)
        if not i:
            print("{}")
            continue
        ops = []
        for op in i.operands:
            if op.type == cs.CS_OP_MEM:
                m = op.mem
                v = [m.segment, m.base, m.index, m.scale, m.disp]
            elif op.type == cs.CS_OP_REG:
                v = op.reg
            else:
                v = op.imm
            ops.append(
                [op.type, v, op.size, op.access, op.avx_bcast, op.avx_zero_opmask]
            )
        out = dict(
            id=i.id,
            size=i.size,
            mnemonic=i.mnemonic,
            args=i.op_str,
            ops=ops,
            groups=i.groups,
            read=i.regs_read,
            write=i.regs_write,
            access=i.regs_access(),
        )
        out.update(
            {
                k: getattr(i, k)
                for k in (
                    "prefix",
                    "opcode",
                    "rex",
                    "addr_size",
                    "modrm",
                    "sib",
                    "disp",
                    "sib_index",
                    "sib_scale",
                    "sib_base",
                    "xop_cc",
                    "sse_cc",
                    "avx_cc",
                    "avx_sae",
                    "avx_rm",
                    "eflags",
                    "modrm_offset",
                    "disp_offset",
                    "disp_size",
                    "imm_offset",
                    "imm_size",
                )
            }
        )
        print(json.dumps(out, separators=(",", ":")))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--library", type=Path)
    p.add_argument("--cases", type=Path)
    p.add_argument("--reference", type=Path, default=WORK / "reference")
    p.add_argument("--legacy-only", action="store_true")
    p.add_argument("--focused-only", action="store_true")
    p.add_argument("--unsigned", action="store_true")
    p.add_argument("--all-contexts", action="store_true")
    p.add_argument("--random-count", type=int, default=0)
    p.add_argument("--strict", action="store_true")
    p.add_argument("--output", type=Path, default=WORK / "x86")
    args = p.parse_args()
    if args.library:
        with args.cases.open() as casesfile:
            reader(args.library, map(json.loads, casesfile))
        return
    args.output.mkdir(parents=True, exist_ok=True)
    sources = cases(args.random_count, args.all_contexts)
    counts = defaultdict(Counter)
    diffs = Counter()
    with tempfile.TemporaryDirectory() as tmp:
        inp = Path(tmp) / "cases"
        with inp.open("w") as f:
            for mode, ss in sorted(sources.items()):
                for syntax in (1, 2):
                    for (pc, b), label in ss.items():
                        if (
                            args.legacy_only
                            and label != "stable-fixture"
                            or args.focused_only
                            and label != "focused"
                        ):
                            continue
                        print(
                            json.dumps([mode, syntax, pc, b.hex(), args.unsigned]),
                            file=f,
                        )
        readers = [
            subprocess.Popen(
                [sys.executable, __file__, "--library", str(path), "--cases", str(inp)],
                stdout=subprocess.PIPE,
                text=True,
            )
            for path in (args.reference, WORK / "rust/release")
        ]
        with inp.open() as lines, (args.output / "mismatches.jsonl").open("w") as log:
            for case, a, b in zip(
                lines, readers[0].stdout, readers[1].stdout, strict=True
            ):
                mode, syntax, pc, data, _ = json.loads(case)
                row = counts[f"{mode}-" + ("intel" if syntax == 1 else "att")]
                row["cases"] += 1
                if a != "{}\n":
                    row["accepted"] += 1
                if a == b:
                    row["exact"] += 1
                    continue
                w, g = json.loads(a), json.loads(b)
                fields = (
                    ["status"] if not w or not g else [k for k in w if w[k] != g.get(k)]
                )
                diffs.update(fields)
                print(
                    json.dumps(
                        dict(
                            mode=mode,
                            syntax=syntax,
                            pc=pc,
                            data=data,
                            fields=fields,
                            w=w,
                            g=g,
                        ),
                        separators=(",", ":"),
                    ),
                    file=log,
                )
        if any(r.wait() for r in readers):
            raise SystemExit("oracle process failed")
    report = dict(counts=counts, mismatches=diffs)
    (args.output / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))
    if diffs and args.strict:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
