"""Derive the full release's emittable x86 IDs from its decode, mapping and printer tables."""

import json
import re
import sys
from stream_corpus import ROOT, WORK

sys.path.insert(0, str(ROOT / "tools"))
from gen_x86_lookup import array
from gen_x86_operands import templates


# readPrefixes consumes these five table entries before readOpcode/getID runs.
PREFIXES = {
    "DATA16_PREFIX",
    "LOCK_PREFIX",
    "REPNE_PREFIX",
    "REP_PREFIX",
    "REX64_PREFIX",
}
EXCLUSIONS = {n.removesuffix("_PREFIX") for n in PREFIXES} | {
    "XACQUIRE",
    "XRELEASE",
    "FCMOVNP",
    "VPCMP",
}
# (input bytes, public enum name, for every canonical mode except where specified).
CONTROLS = {
    "66": None,
    "f0": None,
    "f2": None,
    "f3": None,
    "48": "DEC",
    "6690": "NOP",
    "f00108": "ADD",
    "f2a6": "CMPSB",
    "f3a4": "MOVSB",
    "4890": "DEC",
    "f28600": "XCHG",
    "f38600": "XCHG",
    "f2f00108": "ADD",
    "f3f00108": "ADD",
    **{f"db{m:02x}": "FCMOVNU" for m in range(0xD8, 0xE0)},
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


class PublicIds:
    def __init__(self):
        up = WORK / "upstream/arch/X86"

        def read(name):
            return (up / name).read_text()

        const = (WORK / "upstream/bindings/python/capstone/x86_const.py").read_text()
        self.ids = {
            name: int(n)
            for name, n in re.findall(r"^X86_INS_(\w+) = (\d+)$", const, re.M)
            if name not in ("INVALID", "ENDING")
        }
        self.names = {n: name for name, n in self.ids.items()}
        require(
            len(self.names) == len(self.ids) == 1523,
            "unexpected x86 public enum inventory",
        )
        header = (WORK / "upstream/include/capstone/x86.h").read_text()
        enum = header.split("typedef enum x86_insn {", 1)[1].split("X86_INS_ENDING", 1)[
            0
        ]
        require(
            dict(enumerate(re.findall(r"^\s*X86_INS_(\w+)", enum, re.M)))
            == {0: "INVALID", **self.names},
            "C public enum differs from its numeric bindings",
        )
        code = {
            name: int(n)
            for name, n in re.findall(
                r"^\s*X86_(\w+)\s*=\s*(\d+)", read("X86GenInstrInfo.inc"), re.M
            )
        }
        text = re.sub(
            r"/\*.*?\*/|//[^\n]*",
            "",
            array(read("X86GenDisassemblerTables.inc"), "modRMTable"),
            flags=re.S,
        )
        self.leaves = set(int(v, 0) for v in text.split(",") if v.strip()) - {0}
        self.prefixes = {code[name] for name in PREFIXES}
        raw = self.leaves - self.prefixes
        maps = {
            code[name]: self.ids[public]
            for name, public in re.findall(
                r"^\s*X86_(\w+), X86_INS_(\w+), \d+", read("X86MappingInsn.inc"), re.M
            )
        }
        self.base = maps
        # The only post-decode writes to MCInst.Opcode select an alternate
        # immediate or translate a stand-alone REP/REPNE into a transaction hint.
        dis = read("X86Disassembler.c")
        overrides = set(re.findall(r"MCInst_setOpcode\(mcInst, ([\w>\-]+)\)", dis))
        require(
            overrides
            == {
                "insn->instructionID",
                "NewOpc",
                "X86_XRELEASE_PREFIX",
                "X86_XACQUIRE_PREFIX",
            },
            "unclassified raw opcode assignment",
        )
        self.alternates = {}
        for block, valid in (
            ("IMM3", set(range(8))),
            ("IMM5", set(range(32))),
            ("AVX512ICC", {0, 1, 2, 4, 5, 6}),
        ):
            section = dis.split(f"else if (type == TYPE_{block}) {{", 1)[1].split(
                "#endif", 1
            )[0]
            for before, after in re.findall(
                r"case X86_(\w+):\s*NewOpc = X86_(\w+);", section
            ):
                self.alternates[code[before]] = (code[after], valid)
        # Both full writers must select exactly the same ID-adjusting callback.
        dynamic = []
        for writer in ("X86GenAsmWriter1.inc", "X86GenAsmWriter.inc"):
            expansions = templates(read(writer), code["INSTRUCTION_LIST_END"])
            dynamic.append(
                {i for i, line in enumerate(expansions) if "@SSEAVXCC(" in line}
            )
        require(dynamic[0] == dynamic[1], "syntax writers disagree on ID adjustment")
        self.adjusts = dynamic[0]
        require(
            self.adjusts.isdisjoint(alt for alt, _ in self.alternates.values()),
            "unexpected recursive alias adjustment",
        )
        # X86_ATT_printInst assigns CALL to its 64-bit relative-call spelling.
        assigned = set()
        for printer in ("X86IntelInstPrinter.c", "X86ATTInstPrinter.c"):
            assigned.update(
                re.findall(r"MCInst_setOpcodePub\(MI, X86_INS_(\w+)\)", read(printer))
            )
        require(assigned == {"CALL"}, "unclassified public opcode override")
        self.expected = {self.ids[n] for n in assigned}
        for uid in raw:
            if uid in self.alternates or uid in self.adjusts:
                self.expected.update(
                    self.final(uid, imm, it)
                    for imm in range(256)
                    for it in (False, True)
                )
            else:
                self.expected.add(maps[uid])
        self.vpcmp = {u for u in raw if maps[u] == self.ids["VPCMP"]}
        require(
            len(self.vpcmp) == 120 and self.vpcmp <= self.adjusts,
            "incomplete VPCMP predicate inventory",
        )
        require(
            {self.names[n] for n in self.names.keys() - self.expected} == EXCLUSIONS,
            "unclassified declarations or reachable exclusion",
        )

    def final(self, uid, imm, iterator):
        if uid in self.alternates:
            alt, valid = self.alternates[uid]
            if imm not in valid:
                return self.base[alt]
        base = self.base[uid]
        if uid in self.adjusts and (iterator or base != self.ids["VCMP"]):
            return base + 1 + (imm & 31)
        return base

    def controls(self, by_key):
        for bits in (16, 32, 64):
            for syntax in range(3):
                for it in (0, 1):
                    yield "rename", bits, syntax, 8 | it, 0, bytes.fromhex(
                        "90"
                    ), self.ids["NOP"]
            for hexdata, name in CONTROLS.items():
                if bits == 64 and hexdata in ("48", "4890"):
                    name = "NOP" if hexdata == "4890" else None
                for syntax in range(3):
                    for iterator in (0, 1):
                        yield "id_control", bits, syntax, iterator, 0, bytes.fromhex(
                            hexdata
                        ), self.ids.get(name, 0)
        for imm in (0, 3, 6):
            for rename in (16, 32):
                for syntax in range(3):
                    for flags in (0, 1, 4, 5):
                        yield "predicate_rename", 64, syntax, flags | rename, 0, bytes.fromhex(
                            "62f37d083fc1"
                        ) + bytes(
                            [imm]
                        ), self.ids[
                            "VPCMP"
                        ] + (
                            1 if imm == 3 else imm + 1
                        )
        # Exercise every immediate for each generic VPCMP form, and check the
        # ID of one vector floating compare through both public entry points.
        tested = set()
        for (mode, uid), (data, _, _, immoff, _) in sorted(by_key.items()):
            if uid not in self.vpcmp or uid in tested:
                continue
            tested.add(uid)
            require(immoff == len(data) - 1, "predicate immediate must be last")
            for imm in range(256):
                buf = data[:immoff] + bytes([imm])
                for syntax in range(3):
                    for it in (0, 1):
                        yield "predicate_id", mode, syntax, it, 0, buf, self.final(
                            uid, imm, it
                        )
        require(tested == self.vpcmp, "missing VPCMP opcode witness")
        for imm in (0, 1, 6, 31):
            for s in range(3):
                for it in (0, 1):
                    base = self.ids["VCMP"]
                    yield "predicate_id", 64, s, it, 0, bytes.fromhex(
                        "c5f8c2c1"
                    ) + bytes([imm]), base + ((imm + 1) if it else 0)

    def inventory(self, output, observed, witnesses):
        raw = json.loads((output / "witnesses.json").read_text())
        expected = self.expected
        exact = set(witnesses)
        report = dict(
            declared=len(self.names),
            assignable=len(expected),
            observed=len(observed),
            exact_witnesses=len(exact),
            non_emitted=sorted(EXCLUSIONS),
            missing_reference=[self.names[i] for i in sorted(expected - observed)],
            missing_exact=[self.names[i] for i in sorted(expected - exact)],
            unexpected_reference=sorted(observed - expected),
            unexpected_exact=sorted(exact - expected),
            raw_missing=sorted(
                (self.leaves - self.prefixes) & set(raw["unreached_ids"])
            ),
            raw_unexpected_prefix=sorted(self.prefixes - set(raw["unreached_ids"])),
            raw_outside=raw["outside_leaf_ids"],
        )
        (output / "public-ids.json").write_text(json.dumps(report, indent=2) + "\n")
        (output / "public-id-witnesses.json").write_text(
            json.dumps(
                {self.names[i]: witnesses[i] for i in sorted(exact) if i in self.names},
                indent=2,
            )
            + "\n"
        )
        return (
            expected == observed == exact
            and set(raw["unreached_ids"]) == self.prefixes
            and not raw["outside_leaf_ids"]
            and raw["found_ids"] == len(self.leaves - self.prefixes)
        )
