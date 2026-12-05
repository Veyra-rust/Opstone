#!/usr/bin/env python3
"""Convert the XCore 5.0.9 TableGen decoder, render actions and public mappings."""
import argparse
import ast
import json
import re
import subprocess
from pathlib import Path

PIN = "022575848782a4801fd150fdbc927effcbca0864"
OUT = Path(__file__).resolve().parents[2] / "src/xcore"


def decoder_table(source, name):
    """Normalize 16-bit relative jumps to the common Rust interpreter's 24-bit form."""
    block = source.split(" " + name + "[] = {", 1)[1].split("};", 1)[0]
    ops = {"ExtractField": 1, "FilterValue": 2, "CheckField": 3, "Decode": 5, "Fail": 8}
    code = bytearray()
    positions = {}
    patches = []
    for line in block.splitlines():
        m = re.match(r"/\*\s*(\d+) \*/\s+MCD_OPC_(\w+),(.*)", line)
        if not m:
            continue
        old, command, rest = m.groups()
        values = [
            int(x.strip()) for x in rest.split("//")[0].strip().split(",") if x.strip()
        ]
        positions[int(old)] = len(code)
        code.append(ops[command])
        if command in ("FilterValue", "CheckField"):
            dest = (
                int(old)
                + 1
                + len(values)
                + int.from_bytes(bytes(values[-2:]), "little")
            )
            assert f"Skip to: {dest}" in rest
            code.extend(values[:-2])
            patches.append((len(code), dest))
            code.extend(bytes(3))
        else:
            code.extend(values)
    for ptr, dest in patches:
        code[ptr : ptr + 3] = (positions[dest] - ptr - 3).to_bytes(3, "little")
    return code


def enum_values(header, tag, prefix):
    group = header.split("typedef enum " + tag + " {", 1)[1].split("}", 1)[0]
    return [
        s for s in re.findall(r"^\s*" + prefix + r"(\w+)", group, re.M) if s != "ENDING"
    ]


def writer(source):
    def array(name):
        return source.split(name + "[] = {", 1)[1].split("};", 1)[0]

    words = [int(x) for x in re.findall(r"^\s*(\d+)U", array("OpInfo"), re.M)]
    string = re.sub(r"/\*.*?\*/", "", array("AsmStrs"))
    chars = [
        ord(ast.literal_eval(v)) if v.startswith("'") else int(v)
        for v in re.findall(r"'(?:\\.|[^'\\])+'|\b\d+\b", string)
    ]
    strings = bytes(chars)
    stages = []
    for shift, mask, body in re.findall(
        r"switch \(\(Bits >> (\d+)\) & (\d+)\) \{(.*?)\n  \}", source, re.S
    ):
        cases = {}
        for idx, statements in re.findall(
            r"case (\d+):(.*?)(?=\n  case |\Z)", body, re.S
        ):
            actions = []
            for stmt in re.sub(r"//[^\n]*", "", statements).split(";"):
                stmt = stmt.strip()
                if stmt == "return":
                    actions.append(("return", None))
                    break
                if not stmt or stmt == "break" or stmt.startswith("printInlineJT"):
                    continue
                if stmt.startswith("printOperand"):
                    actions.append(("arg", int(re.search(r"MI, (\d+)", stmt)[1])))
                elif stmt.startswith("SStream_concat0"):
                    actions.append(("text", json.loads(re.search(r'(".*")', stmt)[1])))
                elif stmt.startswith("set_mem_access"):
                    start, reg = re.search(r"MI, (true|false), ([^)]+)", stmt).groups()
                    actions.append(("open" if start == "true" else "close", reg))
                else:
                    assert stmt.startswith("XCore_insn_extract"), stmt
                    actions.append(("fixed", None))
            cases[int(idx)] = actions
        stages.append((int(shift), int(mask), cases))

    def plan(raw):
        bits = words[raw]
        prefix = strings[(bits & 2047) - 1 :].split(b"\0", 1)[0].decode()
        actions = [("open", "0")] if "[" in prefix else []
        if bits == 0:
            return "", []
        for shift, mask, cases in stages:
            for kind, value in cases[(bits >> shift) & mask]:
                if kind == "return":
                    return prefix, actions
                actions.append((kind, value))
        return prefix, actions

    return plan


def build(tree):
    def read(path):
        return subprocess.check_output(
            ["git", "-C", tree, "show", f"{PIN}:{path}"], text=True
        )

    def upstream(file):
        return read("arch/XCore/XCore" + file)

    header = read("include/capstone/xcore.h")
    regs = enum_values(header, "xcore_reg", "XCORE_REG_")
    ids = enum_values(header, "xcore_insn", "XCORE_INS_")
    rawids = {
        k: int(v)
        for k, v in re.findall(r"XCore_(\w+)\s*=\s*(\d+)", upstream("GenInstrInfo.inc"))
    }
    source = upstream("GenDisassemblerTables.inc")
    decode = upstream("Disassembler.c")
    outputs = {
        f"decoder{n}.bin": decoder_table(source, f"DecoderTable{n}") for n in (16, 32)
    }
    plan = writer(upstream("GenAsmWriter.inc"))
    rows = {}
    refs = lambda values: re.findall(r"XCORE_REG_(\w+)", values)
    for op, id_, reads, writes, groups, branch, indirect in re.findall(
        r"XCore_(\w+), XCORE_INS_(\w+),\s*#ifndef CAPSTONE_DIET\s*\{([^}]*)\}, \{([^}]*)\}, \{([^}]*)\}, (\d+), (\d+)",
        upstream("MappingInsn.inc"),
    ):
        assert groups.strip() == "0"
        rows[rawids[op]] = id_, refs(reads), refs(writes), int(branch) or int(indirect)
    assert len(rows) > 180
    regmap = {x.lower(): x for x in regs}

    def static_args(prefix):
        args = prefix.partition(" ")[2].strip()
        result = []
        for p in args.split(","):
            p = p.strip()
            mem = re.fullmatch(r"(\w+)\[(-?\d+|\w+)\]", p)
            if p in regmap:
                result.append(f"Part::FixedReg(Register::{regmap[p]})")
            elif mem and mem[1] in regmap:
                base = regmap[mem[1]]
                idx = regmap.get(mem[2], "INVALID")
                disp = 0 if mem[2] in regmap else int(mem[2])
                result.append(
                    f"Part::FixedMem(Register::{base}, Register::{idx}, {disp})"
                )
        return result

    def regdata(r):
        return "&[" + ", ".join("Register::" + s for s in r) + "]"

    info = [
        "// Generated by tools/stable/gen_xcore.py. See NOTICE.",
        "use super::{Descriptor, InstructionId, Part, Register};",
    ]
    maps = upstream("Mapping.c")
    for cls, source_ids, prefix in [
        ("Register", regs, "REG"),
        ("InstructionId", ids, "INS"),
    ]:
        names = dict(re.findall(r"XCORE_" + prefix + r'_(\w+), "([^"]+)"', maps))
        info += ["impl " + cls + " {"] + [
            f"    pub const {s}: Self = Self({i});" for i, s in enumerate(source_ids)
        ]
        info += [
            "    pub fn name(self) -> Option<&'static str> {",
            "        const NAMES: &[Option<&str>] = &[",
        ]
        info += [
            "            "
            + ("Some(" + json.dumps(names[s]) + ")" if s in names else "None")
            + ","
            for s in source_ids
        ]
        info += [
            "        ];",
            "        NAMES.get(usize::from(self.0)).copied().flatten()",
            "    }",
            "}",
        ]
    info += [
        "#[rustfmt::skip]",
        "pub(super) static DESCRIPTORS: &[Option<Descriptor>] = &[",
    ]
    for raw in range(max(rows) + 1):
        if raw not in rows:
            info += ["    None,"]
            continue
        id_, reads, writes, jump = rows[raw]
        prefix, actions = plan(raw)
        mnem, _, first = prefix.partition(" ")
        parts = ["Part::Text(" + json.dumps(first) + ")"] if first else []
        for kind, x in actions:
            if kind == "text":
                parts.append("Part::Text(" + json.dumps(x) + ")")
            elif kind == "arg":
                parts.append(f"Part::Arg({x})")
            elif kind in ("open", "close"):
                reg = (
                    x
                    if x in ("0", "0xffff", "-0xffff")
                    else str(regs.index(x.removeprefix("XCORE_REG_")))
                )
                parts.append(f"Part::{kind.title()}({reg})")
            elif kind == "fixed":
                parts += static_args(prefix)
        info.append(
            f'    Some(Descriptor {{ name: {json.dumps(mnem)}, id: InstructionId::{id_}, reads: {regdata(reads)}, writes: {regdata(writes)}, jump: {str(bool(jump)).lower()}, parts: &[{", ".join(parts)}] }}),'
        )
    info += ["];"]
    # Recover the operand orders and the fallback opcode/recipe pairs from the
    # reference's named decoder functions. Register unpacking is native Rust.
    named = {}
    for idx, fn in re.findall(
        r"case (\d+):\s*\\\s*if \((Decode\w+Instruction)\(MI, insn", source
    ):
        named[fn] = int(idx)
    packed = []
    for fn, i in sorted(named.items(), key=lambda x: x[1]):
        body = re.search(
            r"static DecodeStatus " + fn + r"\([^;]+?\)\s*\{(.*?)\n\}", decode, re.S
        )[1]
        atoms = []
        for op, n in re.findall(
            r"(DecodeGRRegsRegisterClass|DecodeBitpOperand|MCOperand_CreateImm0)\(Inst, Op(\d)",
            body,
        ):
            kind = {
                "DecodeGRRegsRegisterClass": "Reg",
                "DecodeBitpOperand": "Bit",
                "MCOperand_CreateImm0": "Imm",
            }[op]
            atoms.append(f"Atom::{kind}({int(n)-1})")
        packed.append(f'        {i} => &[{", ".join(atoms)}],')
    info += [
        "use super::Atom;",
        "pub(super) fn atoms(recipe: usize) -> &'static [Atom] {",
        "    match recipe {",
        *packed,
        "        _ => &[],",
        "    }",
        "}",
    ]
    for name, fn in [
        ("short_fallback", "Decode2OpInstructionFail"),
        ("long_fallback", "DecodeL2OpInstructionFail"),
        ("five_fallback", "DecodeL5RInstructionFail"),
    ]:
        body = decode.split("static DecodeStatus " + fn + "(")[1].split("\n}")[0]
        info += [
            "pub(super) fn " + name + "(tag: u32) -> Option<(u16, usize)> {",
            "    match tag {",
        ]
        for val, symbol, rec in re.findall(
            r"case (0x[\da-fA-F]+):\s*MCInst_setOpcode\(Inst, XCore_(\w+)\);\s*return (Decode\w+Instruction)\(",
            body,
        ):
            info.append(f"        {val} => Some(({rawids[symbol]}, {named[rec]})),")
        info += ["        _ => None,", "    }", "}"]
    outputs["tables.rs"] = ("\n".join(info) + "\n").encode()
    return outputs


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("reference", type=Path)
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    for name, data in build(a.reference).items():
        if a.check:
            if (OUT / name).read_bytes() != data:
                raise SystemExit(f"{name} differs")
        else:
            (OUT / name).write_bytes(data)
