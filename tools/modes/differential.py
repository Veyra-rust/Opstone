#!/usr/bin/env python3
"""Compare Opstone ARM/Thumb/x86 public records against a pinned Capstone library."""
import argparse
from collections import Counter, defaultdict
from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import random
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
PIN = "3fac3cfada378a610c23c39cc027df449c27f5be"
ARM_ALIASES = dict(r13="sp", r14="lr", r15="pc", sb="r9", sl="r10", fp="r11", ip="r12")


@dataclass(frozen=True)
class Sample:
    source: str
    location: str
    mode: str
    profile: tuple
    address: int
    data: bytes


def mode(arch, options):
    if arch in ("cs_arch_arm", "arm"):
        return ("thumb" if "CS_MODE_THUMB" in options else "arm") + (
            "be" if "CS_MODE_BIG_ENDIAN" in options else ""
        )
    modes = set(options) & {"CS_MODE_16", "CS_MODE_32", "CS_MODE_64"}
    if len(modes) != 1:
        return None
    return "x" + modes.pop().removeprefix("CS_MODE_")


def sources(ref, omitted, random_count):
    import yaml

    for arch in ("ARM", "X86"):
        for path in sorted((ref / "suite/MC" / arch).glob("*.cs")):
            lines = path.read_text().splitlines()
            opts = re.findall(r"CS_(?:MODE|OPT)_[A-Z_0-9]+", lines[0])
            m = mode(arch.lower(), opts)
            for n, line in enumerate(lines[1:], 2):
                if not line.strip() or line.lstrip().startswith(("#", "//")):
                    continue
                raw, _ = re.split(r"\s*=+\s*", line.strip(), maxsplit=1)
                data = bytes(int(s, 16) for s in re.split(r"[,\s]+", raw))
                yield Sample(
                    "legacy", f"{path.relative_to(ref)}:{n}", m, tuple(opts), 0, data
                )
    for path in sorted((ref / "tests").rglob("*.yaml")):
        text = path.read_text()
        if not re.search(
            r'arch:\s*["\']?(?:CS_ARCH_)?(?:ARM|X86)["\']?\s*$', text, re.I | re.M
        ):
            continue
        doc = yaml.load(text, Loader=getattr(yaml, "CSafeLoader", yaml.SafeLoader))
        for n, case in enumerate(doc["test_cases"], 1):
            q = case["input"]
            arch = q["arch"].lower()
            if arch not in {"cs_arch_arm", "cs_arch_x86", "arm", "x86"}:
                continue
            options = tuple(q.get("options", []))
            m = mode(arch, options)
            if m is None:
                omitted["ambiguous x86 mode"] += 1
                continue
            if case.get("skip"):
                omitted["upstream-skipped YAML cases"] += 1
                continue
            if "CS_OPT_SKIPDATA" in options:
                omitted["skip-data pseudo-instruction mode"] += 1
                continue
            yield Sample(
                "yaml",
                f"{path.relative_to(ref)}#{n}",
                m,
                options,
                q.get("address", 0),
                bytes(q["bytes"]),
            )
    iterator = (ref / "tests/integration/test_iter.c").read_text().replace("\\\n", "")
    for symbol, m in (("ARM_CODE", "arm"), ("ARM_CODE2", "arm"), ("THUMB_CODE", "thumb"),
                      ("THUMB_CODE2", "thumb"), ("X86_CODE32", "x32"), ("X86_CODE64", "x64")):
        raw = re.search(r"^#define " + symbol + r'\s+"([^"]+)"', iterator, re.M)
        address = re.search(r"address = (0x[0-9a-fA-F]+);", iterator)
        if not raw or not address:
            raise ValueError(f"Unrecognized C iterator fixture {symbol}")
        data = bytes.fromhex(raw[1].replace("\\x", ""))
        yield Sample("integration", "tests/integration/test_iter.c " + symbol, m, (),
                     int(address[1], 0), data)
    directory = ROOT / "tests/reference/modes"
    for row in (directory / "focused.txt").read_text().splitlines():
        if row.strip() and not row.startswith("#"):
            m, pc, data, label = row.split()
            yield Sample("focused", label, m, (), int(pc, 16), bytes.fromhex(data))
    for m in ("arm", "thumb", "x32", "x64"):
        yield Sample(
            "compiled",
            f"workload.c ({m})",
            m,
            (),
            0x1000,
            bytes.fromhex((directory / (m + ".hex")).read_text()),
        )

    for m in ("arm", "thumb", "x32", "x64"):
        rng = random.Random(0x672)
        for i in range(random_count):
            n = 15 if m.startswith("x") else 4
            yield Sample(
                "sampled", f"seed=0x672/{i}", m, (), 0x1000 + i * 16, rng.randbytes(n)
            )


def load_capstone(ref, build):
    if (
        subprocess.check_output(
            ["git", "-C", ref, "rev-parse", "HEAD"], text=True
        ).strip()
        != PIN
    ):
        raise SystemExit(f"Expected reference revision {PIN}")
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(ref / "bindings/python"))
    os.environ["LIBCAPSTONE_PATH"] = str(build.resolve())
    import capstone

    if Path(capstone._cs._name).resolve().parent != build.resolve():
        raise SystemExit(
            "Expected the shared library built with tools/modes/build-reference.sh"
        )
    return capstone


def handle(cs, mode_name, options):
    if mode_name.startswith("x"):
        arch = cs.CS_ARCH_X86
        bits = {"x16": cs.CS_MODE_16, "x32": cs.CS_MODE_32, "x64": cs.CS_MODE_64}[mode_name]
    else:
        arch = cs.CS_ARCH_ARM
        bits = cs.CS_MODE_THUMB if mode_name.startswith("thumb") else cs.CS_MODE_ARM
        if mode_name.endswith("be"):
            bits |= cs.CS_MODE_BIG_ENDIAN
        if "CS_MODE_V8" in options:
            bits |= cs.CS_MODE_V8
        if "CS_MODE_MCLASS" in options:
            bits |= cs.CS_MODE_MCLASS
    h = cs.Cs(arch, bits)
    h.detail = True
    return h


def arm_shift(cs, insn, shift):
    names = {
        getattr(cs.arm_const, "ARM_SFT_" + s.upper()): s
        for s in ("lsl", "lsr", "asr", "ror", "rrx")
    }
    if shift.type == cs.arm_const.ARM_SFT_UXTW:
        return ["uxtw",shift.value]
    if shift.type in names:
        return [names[shift.type], shift.value]
    if shift.type in {k + 7 for k in names}:
        r = insn.reg_name(shift.value)
        return [names[shift.type - 7], ARM_ALIASES.get(r, r)]
    return None if not shift.type else [shift.type, shift.value]


def oracle_record(cs, insn, mode_name):
    x86 = mode_name.startswith("x")

    def reg(n):
        if not n:
            return None
        name = insn.reg_name(n)
        return name if x86 else ARM_ALIASES.get(name, name)

    ops = []
    for op in insn.operands:
        if op.type == cs.CS_OP_REG:
            kind, value = "reg", reg(op.reg)
        elif op.type == cs.CS_OP_IMM:
            kind, value = "imm", op.imm
        elif op.type == cs.CS_OP_MEM:
            m = op.mem
            kind, value = "mem", dict(base=reg(m.base), index=reg(m.index), disp=m.disp)
            if x86:
                value.update(segment=reg(m.segment), scale=m.scale)
            else:
                if op.subtracted:
                    value["disp"] = -value["disp"]
                value["subtract"] = bool(m.index and m.scale < 0)
                value["post"] = insn.post_index
                value["align"] = m.align
        elif not x86 and op.type == cs.CS_OP_FP:
            kind, value = "fp", op.fp
        else:
            kind, value = f"special-{op.type}", None
            if not x86:
                if op.type in (cs.arm_const.ARM_OP_CIMM, cs.arm_const.ARM_OP_PIMM):
                    kind = "cimm" if op.type == cs.arm_const.ARM_OP_CIMM else "pimm"
                    value = op.imm
                elif op.type in (cs.arm_const.ARM_OP_SETEND,):
                    kind, value = "setend", op.setend
                else:
                    sysop = op.value.sysop
                    value = dict(raw=sysop.reg.raw_val, psr_bits=sysop.psr_bits,
                                 sysm=sysop.sysm, mask=sysop.msr_mask)
        o = dict(kind=kind, value=value, access=op.access)
        if x86:
            o["width"] = op.size * 8
            o["broadcast"] = (None, 2, 4, 8, 16)[op.avx_bcast]
            o["zeroing"] = op.avx_zero_opmask
        else:
            o["shift"] = arm_shift(cs, insn, op.shift)
            lane = op.neon_lane if op.neon_lane >= 0 else op.vector_index
            if lane >= 0:
                o["lane"] = lane
        ops.append(o)
    read, written = insn.regs_access()
    read = sorted(set(map(reg, read)))
    written = sorted(set(map(reg, written)))
    cc = None if x86 or insn.cc not in range(14) else insn.cc
    flow = "next"
    m = insn.insn_name()
    groups = insn.groups
    if (
        cs.CS_GRP_INT in groups
        or cs.CS_GRP_IRET in groups
        or m
        in (
            "ud0",
            "ud1",
            "ud2",
            "hlt",
            "sysret",
            "sysretq",
            "sysexit",
            "sysenter",
            "syscall",
            "bkpt",
            "trap",
            "__brkdiv0",
            "udf",
        )
    ):
        flow = "stop"
    elif cs.CS_GRP_RET in groups or (
        not x86
        and (
            m in ("bx", "bxns")
            and ops
            and ops[0]["value"] == "lr"
            or m == "mov"
            and [op["value"] for op in ops] == ["pc", "lr"]
            and not ops[1]["shift"]
        )
    ):
        flow = "conditional" if cc is not None else "return"
    elif cs.CS_GRP_CALL in groups:
        flow = "call"
    elif m in ("loop", "loope", "loopne"):
        flow = "conditional"
    elif cs.CS_GRP_JUMP in groups or (not x86 and "pc" in written):
        conditional = (x86 and m not in ("jmp", "ljmp")) or (
            not x86 and (cc is not None or m in ("cbz", "cbnz"))
        )
        flow = "conditional" if conditional else "jump"
    target = (
        next((o["value"] for o in reversed(ops) if o["kind"] == "imm"), None)
        if flow in ("jump", "conditional", "call")
        and (x86 or m in ("b", "bl", "blx", "cbz", "cbnz"))
        else None
    )
    if not x86 and m in ("bx", "blx", "bxns", "blxns") and ops and ops[0]["value"] == "pc":
        # The exchange target is the pipelined architectural PC, aligned for ARM.
        target = (insn.address + (4 if mode_name.startswith("thumb") else 8)) & 0xfffffffc
    if target is not None:
        target &= (1 << 64) - 1
    r = dict(
        size=insn.size,
        id=insn.id,
        text=(insn.mnemonic + " " + insn.op_str).rstrip(),
        operands=ops,
        read=read,
        write=written,
        flags=(
            bool(set(written) & {"rflags", "eflags", "flags"})
            if x86
            else insn.update_flags
        ),
        flow=flow,
        target=target,
    )
    if not x86 and m in ("le", "letp", "wls", "wlstp"):
        r.update(flow="conditional", target=ops[-1]["value"])
    if x86:
        r.update(sae=insn.avx_sae, rounding=insn.avx_rm or None)
    else:
        flags = insn.cps_flag
        cps = 0 if flags == cs.arm_const.ARM_CPSFLAG_NONE else flags or None
        barrier = insn.mem_barrier if insn.mnemonic in ("dmb", "dsb", "isb") else None
        r.update(
            condition=cc,
            writeback=insn.writeback,
            cps_flags=cps,
            barrier=barrier,
            vector_predicate=insn.vcc if insn.vcc in (1, 2) else None,
            predicate_mask=insn.pred_mask or None,
        )
    r["_groups"] = [insn.group_name(g) for g in insn.groups if g >= 128]
    return r


def rejected(data, mode_name, h, address):
    if not data:
        return {"error": "truncated"}
    if mode_name.startswith("arm") and len(data) < 4:
        return {"error": "truncated"}
    if mode_name.startswith("thumb"):
        endian = "big" if mode_name.endswith("be") else "little"
        width = (
            4
            if len(data) >= 2 and int.from_bytes(data[:2], endian) >> 11 in (29, 30, 31)
            else 2
        )
        if len(data) < width:
            return {"error": "truncated"}
    if mode_name.startswith("x") and len(data) < 15:
        filled = next(h.disasm(data + bytes(15 - len(data)), address, 1), None)
        if filled is not None and filled.size > len(data):
            return {"error": "truncated"}
    # x86 has no separate incomplete-input status in Capstone's public API.
    return {"error": "rejected"}


def diff(want, got):
    if "error" in want or "error" in got:
        if want.get("error") == "rejected" and got.get("error") in (
            "invalid",
            "truncated",
        ):
            return []
        if want.get("error") == got.get("error"):
            return []
        return ["status"]
    fields = []
    for k, v in want.items():
        if k == "operands" or k.startswith("_"):
            continue
        if k not in got or v != got[k]:
            fields.append(k)
    a, b = want["operands"], got.get("operands", [])
    if len(a) != len(b):
        fields.append("operand_count")
    for field in ("kind", "value", "access", "width", "shift", "lane", "broadcast", "zeroing"):
        if any(left.get(field) != right.get(field) for left, right in zip(a, b)):
            fields.append("operand." + field)
    return fields


def collect(cs, ref, out, random_count):
    omitted = Counter()
    records = {}
    with (out / "cases.jsonl").open("w") as sink:
        for sample in sources(ref, omitted, random_count):
            if sample.mode is None:
                omitted["unsupported legacy mode"] += 1
                continue
            h = handle(cs, sample.mode, sample.profile)
            decoded = list(
                h.disasm(
                    sample.data, sample.address, 1 if sample.source == "sampled" else 0
                )
            )
            pieces = [(bytes(i.bytes), i.address) for i in decoded]
            consumed = sum(map(lambda item: len(item[0]), pieces))
            if not pieces or (
                sample.source != "sampled" and consumed < len(sample.data)
            ):
                pieces.append((sample.data[consumed:], sample.address + consumed))

            if sample.source == "sampled":
                pieces = [(sample.data, sample.address)]

            def emit(mode, pc, data, want, stream=False):
                setting = mode
                if "CS_MODE_V8" in sample.profile:
                    setting += "+v8"
                if "CS_MODE_MCLASS" in sample.profile:
                    setting += "+mclass"
                request = (
                    f"{'stream' if stream else 'one'} {setting} {pc:x} {data.hex() or '-'}"
                )
                json.dump(
                    dict(
                        source=sample.source,
                        location=sample.location,
                        mode=mode,
                        request=request,
                        want=want,
                    ),
                    sink,
                    separators=(",", ":"),
                )
                sink.write("\n")

            for data, address in pieces:
                key = (
                    sample.mode,
                    tuple(
                        o
                        for o in sample.profile
                        if o in ("CS_MODE_V8", "CS_MODE_MCLASS")
                    ),
                    address,
                    data,
                )
                if key not in records:
                    # A new handle is necessary for independent Thumb words. An
                    # IT instruction can predicate a subsequent cs_disasm call.
                    once = handle(cs, sample.mode, key[1])
                    insn = next(once.disasm(data, address, 1), None)
                    records[key] = (
                        oracle_record(cs, insn, sample.mode)
                        if insn is not None
                        else rejected(data, sample.mode, once, address)
                    )
                emit(sample.mode, address, data, records[key])
            if sample.source in ("compiled", "focused", "integration") and len(pieces) > 1:
                expected = [oracle_record(cs, i, sample.mode) for i in decoded]
                if consumed < len(sample.data):
                    expected.append(
                        rejected(
                            sample.data[consumed:],
                            sample.mode,
                            h,
                            sample.address + consumed,
                        )
                    )
                emit(sample.mode, sample.address, sample.data, expected, True)
    (out / "omissions.json").write_text(json.dumps(omitted, indent=2) + "\n")


def compare(rows, actual, out):
    stats = defaultdict(Counter)
    mismatches = defaultdict(Counter)
    unsupported = defaultdict(Counter)
    groups = defaultdict(Counter)
    statuses = defaultdict(Counter)
    seen_ids = defaultdict(set)
    covered_ids = defaultdict(set)
    failing = 0
    with (out / "mismatches.jsonl").open("w") as log:
        for row in rows:
            source, mode, key, want = (
                row["source"],
                row["mode"],
                row["request"],
                row["want"],
            )
            got = actual[key]
            stream = key.startswith("stream ")
            label = f"{source}{'-streams' if stream else ''}/{mode}"
            scores = stats[label]
            scores["cases"] += 1
            if stream:
                fields = [] if len(want) == len(got) else ["stream_length"]
                for a, b in zip(want, got):
                    fields.extend(diff(a, b))
                fields = sorted(set(fields))
            else:
                fields = diff(want, got)
                status = got.get("error", "decoded")
                statuses[label][want.get("error", "decoded") + "/" + status] += 1
                if "id" in want:
                    seen_ids[mode].add(want["id"])
                    if got.get("id") == want["id"]:
                        covered_ids[mode].add(want["id"])
                scores["rust_" + status] += 1
                scores["capstone_" + want.get("error", "decoded")] += 1
                if "error" not in want and status != "decoded":
                    unsupported[mode][want["text"].split()[0]] += 1
                    groups[mode].update(want["_groups"] or ["(no feature group)"])
                if "error" not in want and "error" not in got:
                    scores["both_decoded"] += 1
                    scores["text_exact"] += "text" not in fields
                    scores["structured_exact"] += not (set(fields) - {"text"})
            scores["all_fields_exact"] += not fields
            if fields:
                failing += 1
                mismatches[label].update(fields)
                print(
                    json.dumps(
                        dict(**row, got=got, fields=fields), separators=(",", ":")
                    ),
                    file=log,
                )
    summary = dict(
        revision=PIN,
        compared_rows=len(rows),
        unique_requests=len(actual),
        mismatched_rows=failing,
        counts=stats,
        fields=mismatches,
        missing_mnemonics=unsupported,
        missed_feature_groups=groups,
        statuses=statuses,
        public_ids={
            m: dict(seen=len(ids), observed_with_matching_id=len(covered_ids[m]))
            for m, ids in seen_ids.items()
        },
        exclusions=json.loads((out / "omissions.json").read_text()),
    )
    (out / "summary.json").write_text(
        json.dumps(summary, indent=2, sort_keys=True) + "\n"
    )
    for label, s in sorted(stats.items()):
        print(label, dict(s))
    return failing


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    p.add_argument("--build", type=Path, default=ROOT / "target/reference-modes")
    p.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/modes_probe"
    )
    p.add_argument("--output", type=Path, default=ROOT / "target/mode-differential")
    p.add_argument("--reference-only", action="store_true")
    p.add_argument(
        "--reuse-reference",
        action="store_true",
        help="reuse existing collected reference records",
    )
    p.add_argument(
        "--strict",
        action="store_true",
        help="fail on any status, field, or formatting mismatch",
    )
    p.add_argument(
        "--random-count", type=int, default=4096, help="sample count per mode"
    )
    args = p.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    if not args.reuse_reference:
        collect(
            load_capstone(args.reference.resolve(), args.build),
            args.reference,
            args.output,
            args.random_count,
        )
    rows = [
        json.loads(line)
        for line in (args.output / "cases.jsonl").read_text().splitlines()
    ]
    keys = list(dict.fromkeys(r["request"] for r in rows))
    print(
        f"{len(rows)} fixture inputs including streams, {len(keys)} distinct mode/address/byte requests"
    )
    if args.reference_only:
        return
    output = subprocess.check_output(
        [args.probe], input="\n".join(keys) + "\n", text=True
    )
    answers = output.splitlines()
    if len(answers) != len(keys):
        raise SystemExit(f"Probe returned {len(answers)} of {len(keys)} results")
    failures = compare(rows, dict(zip(keys, map(json.loads, answers))), args.output)
    if args.strict and failures:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
