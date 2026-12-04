#!/usr/bin/env python3
"""Compare complete records from both processes. Requires PyYAML 6."""
import argparse
from collections import Counter, defaultdict
from dataclasses import dataclass
from functools import lru_cache
import json
from pathlib import Path
import random
import re
import subprocess

import yaml

ROOT = Path(__file__).resolve().parents[1]
PIN = "3fac3cfada378a610c23c39cc027df449c27f5be"
OPTIONS = {
    "CS_MODE_BIG_ENDIAN": 1,
    "CS_MODE_APPLE_PROPRIETARY": 2,
    "CS_OPT_ONLY_OFFSET_BRANCH": 4,
    "CS_OPT_DETAIL_REAL": 8,
    "CS_OPT_SYNTAX_CS_REG_ALIAS": 16,
    "CS_OPT_SYNTAX_AARCH64_EXPLICIT_WIDE_IMM": 32,
    "CS_OPT_UNSIGNED": 64,
    "CS_MODE_ARM": 0,
    "CS_MODE_LITTLE_ENDIAN": 0,
    "CS_OPT_DETAIL": 0,
    "CS_OPT_DETAIL_ALIAS": 0,
}
FIELDS = [
    "id",
    "alias_id",
    "size",
    "cc",
    "update_flags",
    "writeback",
    "post_index",
    "read",
    "write",
    "illegal",
    "mnemonic",
    "op_str",
]
OP_FIELDS = ["type", "value", "access", "shift", "ext", "vas", "lane", "vreg", "list"]


@dataclass(frozen=True)
class Case:
    source: str
    location: str
    group: str
    address: int
    flags: int
    data: bytes
    expected_asm: str | None = None

    @property
    def key(self):
        return f"{self.address:x} {self.flags} {self.data.hex() or '-'}"


def fixtures(ref, unusable):
    # Mixed-architecture issue/detail files can contain AArch64 fixtures too.
    for path in sorted((ref / "tests").rglob("*.yaml")):
        rel = path.relative_to(ref)
        text = path.read_text()
        if "aarch64" not in text.lower() and "arm64" not in text.lower():
            continue
        document = yaml.load(text, Loader=getattr(yaml, "CSafeLoader", yaml.SafeLoader))
        for n, case in enumerate(document["test_cases"], 1):
            req = case["input"]
            if str(req["arch"]).lower() not in {
                "aarch64",
                "arm64",
                "cs_arch_aarch64",
                "cs_arch_arm64",
            }:
                continue
            group = rel.parts[3] if len(rel.parts) > 4 else rel.stem.split(".")[0]
            fl = 0
            for opt in req.get("options", []):
                if isinstance(opt, str) and opt.startswith("CS_"):
                    fl |= OPTIONS[opt]
            data = bytes(req["bytes"])
            base = req.get("address", 0)
            expectations = case.get("expected", {}).get("insns", [])
            for i in range(0, max(1, len(data)), 4):
                src = "yaml-skipped-upstream" if case.get("skip") else "yaml"
                expected = (
                    expectations[i // 4].get("asm_text")
                    if i // 4 < len(expectations)
                    else None
                )
                yield Case(
                    src,
                    f"{rel}#{n}+{i}",
                    group,
                    base + i,
                    fl,
                    data[i : i + 4],
                    expected,
                )
    for path in sorted((ref / "suite/MC/AArch64").rglob("*.cs")):
        for i, line in enumerate(path.read_text().splitlines(), 1):
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            raw, _ = re.split(r"\s*=+\s*", line.strip(), maxsplit=1)
            tokens = [s for s in re.split(r"[,\s]+", raw) if s]
            if len(tokens) == 1 and len(tokens[0]) > 4:
                value = int(tokens[0], 16)
                if value > 0xFFFFFFFF:
                    unusable.append(
                        f"{path.relative_to(ref)}:{i} {tokens[0]} exceeds 32 bits"
                    )
                    continue
                data = value.to_bytes(4, "little")
            else:
                data = bytes(int(b, 16) for b in tokens)
            yield Case(
                "legacy",
                f"{path.relative_to(ref)}:{i}",
                path.stem.split(".")[0],
                0,
                0,
                data,
            )
    rel = Path("tests/integration/test_iter.c")
    c_source = (ref / rel).read_text()
    literal = re.search(r'#define AARCH64_CODE\s+\\\s+"([^"]+)"', c_source)[1]
    start = int(re.search(r"address = (0x[0-9a-fA-F]+);", c_source)[1], 16)
    data = bytes.fromhex(literal.replace("\\x", ""))
    for i in range(0, len(data), 4):
        yield Case(
            "integration-iterator",
            f"{rel}+{i}",
            "test_iter",
            start + i,
            0,
            data[i : i + 4],
        )
    for line in (ROOT / "tests/reference/focused.txt").read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        addr, flags, data, name = line.split()
        yield Case(
            "focused",
            name,
            name,
            int(addr, 16),
            int(flags),
            bytes.fromhex(data.replace("-", "")),
        )


def query(engine, keys):
    process = subprocess.run(
        [str(engine)],
        input="\n".join(keys) + "\n",
        text=True,
        stdout=subprocess.PIPE,
        check=True,
    )
    lines = process.stdout.splitlines()
    if len(keys) != len(lines):
        raise RuntimeError(
            f"{engine} returned {len(lines)} lines for {len(keys)} inputs"
        )
    return {k: json.loads(v) for k, v in zip(keys, lines)}


def mismatches(want, got):
    if "error" in want or "error" in got:
        return [] if want.get("error") == got.get("error") else ["status"]
    diff = []
    for field in FIELDS:
        a, b = want[field], got.get(field)
        if field not in got or a != b:
            diff.append(field)
    ops = want["operands"]
    other = got.get("operands", [])
    if "operands" not in got or len(ops) != len(other):
        diff.append("operand_count")
    for key in OP_FIELDS:
        if any(key not in b or a[key] != b[key] for a, b in zip(ops, other)):
            diff.append("operand." + key)
    return diff


def normalized_asm(text):
    """Like cstest, permit case, spacing, radix and 64-bit two's-complement variation."""

    def number(match):
        value = int(match[0], 16 if "0x" in match[0] else 10)
        return str(value % (1 << 64))

    return re.sub(r"-?0x[0-9a-f]+|-\d+", number, " ".join(text.lower().split()))


def compare(ref, engine, output, random_count, strict, real_details, alternate_options):
    if (
        subprocess.check_output(
            ["git", "-C", str(ref), "rev-parse", "HEAD"], text=True
        ).strip()
        != PIN
    ):
        raise SystemExit(f"Pinned reference required: {PIN}")
    unusable = []
    cases = list(fixtures(ref, unusable))
    if real_details:
        cases += [
            Case(
                "yaml-real-details",
                c.location,
                c.group,
                c.address,
                c.flags | 8,
                c.data,
                c.expected_asm,
            )
            for c in cases
            if c.source == "yaml"
        ]
    if alternate_options:
        # Relocate each word and change byte order without changing its encoding.
        cases += [
            Case(
                "yaml-alternate-options",
                c.location,
                c.group,
                0x10001FF8,
                (c.flags & 2) | 1 | 16 | 32 | 64,
                c.data if c.flags & 1 else c.data[::-1],
            )
            for c in cases
            if c.source == "yaml"
        ]
    rng = random.Random(0xA64)
    cases.extend(
        Case(
            "sampled-words",
            f"seed=0xa64 index={i}",
            "sample",
            0x1000 + i * 4,
            0,
            rng.getrandbits(32).to_bytes(4, "little"),
        )
        for i in range(random_count)
    )
    keys = list(dict.fromkeys(c.key for c in cases))
    output.mkdir(parents=True, exist_ok=True)
    reference = query(ROOT / "target/reference/reference", keys)
    if not engine:
        inventory = Counter(case.source for case in cases)
        print(
            f"{len(keys)} unique requests through Capstone. Input rows: {dict(inventory)}"
        )
        (output / "inventory.json").write_text(
            json.dumps(
                {"rows": inventory, "unique": len(keys), "malformed": unusable},
                indent=2,
            )
            + "\n"
        )
        return
    actual = query(engine, keys)

    stream_cases = [c for c in cases if c.source == "integration-iterator"]
    stream_path = output / "test-iter.bin"
    stream_path.write_bytes(b"".join(c.data for c in stream_cases))
    for program, records in [
        (ROOT / "target/reference/reference", reference),
        (engine, actual),
    ]:
        out = subprocess.check_output(
            [program, "stream", stream_path, f"{stream_cases[0].address:x}"], text=True
        )
        streamed = [json.loads(line) for line in out.splitlines()]
        if streamed != [records[c.key] for c in stream_cases]:
            raise RuntimeError(
                f"{program}: iterator and single-instruction results differ"
            )

    @lru_cache(maxsize=None)
    def fields(key):
        return mismatches(reference[key], actual[key])

    counts = defaultdict(Counter)
    bad_fields = defaultdict(Counter)
    gaps = defaultdict(Counter)
    status = defaultdict(Counter)
    omissions = Counter()
    fixture_asm = defaultdict(Counter)
    mismatch_path = output / "mismatches.jsonl"
    with mismatch_path.open("w") as stream:
        for case in cases:
            key = case.key
            want, got = reference[key], actual[key]
            orig, rust = want.get("error", "decoded"), got.get("error", "decoded")
            bad = fields(key)
            if case.expected_asm is not None:
                expected = normalized_asm(case.expected_asm)
                astats = fixture_asm[case.source]
                astats["checked"] += 1
                for name, record in (("capstone", want), ("opstone", got)):
                    if "error" not in record:
                        text = record["mnemonic"] + " " + record["op_str"]
                        astats[name] += normalized_asm(text) == expected
            stats = counts[case.source]
            stats["inputs"] += 1
            stats["matches"] += not bad
            stats["both_decoded"] += orig == rust == "decoded"
            stats["both_rejected"] += orig != "decoded" and orig == rust
            stats["text_exact"] += orig == rust == "decoded" and not (
                {"mnemonic", "op_str"} & set(bad)
            )
            stats["structured_exact"] += orig == rust == "decoded" and not (
                set(bad) - {"mnemonic", "op_str"}
            )
            status[case.source][orig + "/" + rust] += 1
            if bad:
                bad_fields[case.source].update(bad)
                reason = orig + "/" + rust if "status" in bad else "field mismatch"
                gaps[case.source][case.group + " | " + reason] += 1
                if orig == "decoded" and rust != "decoded" and case.source == "yaml":
                    omissions[want["mnemonic"]] += 1
                print(
                    json.dumps(
                        {
                            "source": case.source,
                            "location": case.location,
                            "request": key,
                            "fields": bad,
                            "reference": want,
                            "rust": got,
                        },
                        separators=(",", ":"),
                    ),
                    file=stream,
                )
    summary = {
        "revision": PIN,
        "malformed_legacy_inputs": unusable,
        "unique_requests": len(keys),
        "unique_exact": sum(not fields(k) for k in keys),
        "files": dict(
            Counter(
                source
                for source, _ in {
                    (c.source, c.location.split("#")[0].split(":")[0])
                    for c in cases
                    if c.source.startswith("yaml") or c.source == "legacy"
                }
            )
        ),
        "counts": counts,
        "yaml_expected_text": fixture_asm,
        "statuses": status,
        "fields": bad_fields,
        "families_with_mismatches": gaps,
        "omitted_yaml_mnemonics": omissions,
    }
    (output / "summary.json").write_text(
        json.dumps(summary, sort_keys=True, indent=2) + "\n"
    )
    for name, stats in counts.items():
        print(name, dict(stats))
    print(f"{summary['unique_exact']} / {len(keys)} unique requests match")
    if strict and any(bad_fields.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    parser.add_argument(
        "--probe", type=Path, default=ROOT / "target/release/examples/probe"
    )
    parser.add_argument("--output", type=Path, default=ROOT / "target/differential")
    parser.add_argument(
        "--real-details",
        action="store_true",
        help="also check all active YAML words with forced real detail",
    )
    parser.add_argument(
        "--alternate-options",
        action="store_true",
        help="also check relocated big-endian instructions with register aliases, unsigned and explicit-wide-immediate syntax",
    )
    parser.add_argument("--random-count", type=int, default=4096)
    parser.add_argument(
        "--inventory-only",
        action="store_true",
        help="exercise the reference and inventory inputs",
    )
    parser.add_argument(
        "--strict", action="store_true", help="exit nonzero on any mismatch"
    )
    args = parser.parse_args()
    compare(
        args.reference,
        None if args.inventory_only else args.probe,
        args.output,
        args.random_count,
        args.strict,
        args.real_details,
        args.alternate_options,
    )
