#!/usr/bin/env python3
"""Extract public identifiers, register accesses and system aliases from pinned TableGen output."""
import argparse
import re
import subprocess
from pathlib import Path

PIN = "3fac3cfada378a610c23c39cc027df449c27f5be"
OUT = Path(__file__).resolve().parents[1] / "src/aarch64/data"
NOTICE = (
    "// Derived from Capstone's AArch64 TableGen output. See licenses/ and NOTICE.\n"
)


def flags(expr, values):
    result = 0
    for key in expr.strip().split(" | "):
        result |= values[key]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    src = parser.parse_args().checkout.resolve()

    def read(path):
        # Read the named Git object, independent of the state of the working tree.
        return subprocess.check_output(
            ["git", "-C", src, "show", f"{PIN}:{path}"], text=True
        )

    def table(name):
        return read(f"arch/AArch64/AArch64Gen{name}.inc")

    header = read("include/capstone/aarch64.h")
    insn_enum = header.split("typedef enum aarch64_insn {")[1].split("}")[0]
    ids = {
        name: i
        for i, name in enumerate(re.findall(r"^\s*AARCH64_INS_(\w+),", insn_enum, re.M))
    }
    regs = dict(
        (key, int(value))
        for key, value in re.findall(r"^\s*AARCH64_REG_(\w+) = (\d+),", header, re.M)
    )
    for alias, target in re.findall(
        r"^\s*AARCH64_REG_(\w+) = AARCH64_REG_(\w+),", header, re.M
    ):
        regs[alias] = regs[target]
    OUT.mkdir(exist_ok=True, parents=True)
    (OUT / "ids.inc.rs").write_text(
        NOTICE
        + "impl InstructionId {\n"
        + "".join(
            f"    pub const {name}: Self = Self({value});\n"
            for name, value in ids.items()
        )
        + "}\nimpl Register {\n"
        + "".join(
            f"    pub const {name}: Self = Self({value});\n"
            for name, value in regs.items()
        )
        + "}\n"
    )

    access = {
        "CS_AC_INVALID": 0,
        "CS_AC_READ": 1,
        "CS_AC_WRITE": 2,
        "CS_AC_READ_WRITE": 3,
    }
    types = {
        "CS_OP_REG": 1,
        "CS_OP_IMM": 2,
        "CS_OP_FP": 3,
        "CS_OP_MEM": 128,
        "CS_OP_BOUND": 64,
    }
    op_rows = re.split(
        r"/\* AARCH64_\w+ \((\d+)\) - AARCH64_INS_\w+ - ", table("CSMappingInsnOp")
    )[1:]
    schemas = {}
    for index, body in zip(op_rows[::2], op_rows[1::2]):
        schemas[int(index)] = [
            (flags(kind, types), flags(acc, access))
            for kind, acc in re.findall(r"\{ (CS_OP_[^,]+), (CS_AC_[^,]+),", body)
        ]

    insns = re.findall(
        r"AArch64_(\w+) /\* (\d+) \*/, AARCH64_INS_(\w+),\s*#ifndef CAPSTONE_DIET\s*"
        r"\{([^}]+)\}, \{([^}]+)\},[^\n]*?(?:\.mem_acc = ([^}]+)|\{\{ 0 )\}",
        table("CSMappingInsn"),
    )
    assert len(insns) == len(schemas) == 8264
    records = []
    # Intern identical metadata (many vector shapes share a description).
    meta = {}
    for name, idx, public, r, w, mem in insns:

        def regseq(s):
            return [regs[n] for n in re.findall(r"AARCH64_REG_(\w+)", s)]

        desc = f"Meta {{ id:{ids[public]}, read:&{regseq(r)}, write:&{regseq(w)}, mem:{flags(mem,access) if mem else 0}, ops:&{schemas[int(idx)]} }}"
        desc_id = meta.setdefault(desc, len(meta))
        assert len(records) == int(idx)
        records.append(f'("{name}", {desc_id})')
    aliases = [
        (name, ids["ALIAS_" + key])
        for key, name in re.findall(
            r'\{ AARCH64_INS_ALIAS_(\w+), "(\w+)" \}',
            table("CSAliasMnemMap") + read("arch/AArch64/AArch64Mapping.c"),
        )
    ]
    out = [NOTICE]

    def array(name, ty, rows):
        out.extend(
            [f"static {name}: &[{ty}] = &[\n", *(row + ",\n" for row in rows), "];\n"]
        )

    array("METADATA", "Meta", meta)
    array("OPCODES", "(&str,u16)", records)
    array("ALIAS_IDS", "(&str,u16)", (f'("{s}", {v})' for s, v in sorted(aliases)))
    sys_rows = []
    source = table("SystemOperands")
    for name, group in [
        ("dc", "DCsList"),
        ("at", "ATsList"),
        ("ic", "ICsList"),
        ("tlbi", "TLBITable"),
    ]:
        body = source.split(f" {group}[] = {{")[1].split("};")[0]
        for spelling, key, encoding, needs_reg in re.findall(
            r'"(\w+)", \{ .raw_val = (AARCH64_\w+) \}, (0x[\dA-Fa-f]+),\s*(true|false)?',
            body,
        ):
            value = int(re.search(rf"\b{key} = (0x[\da-fA-F]+)", header)[1], 16)
            sys_rows.append(
                (
                    int(encoding, 16),
                    f'({int(encoding,16)}, "{name}", "{spelling.lower()}", {value}, {needs_reg or "true"})',
                )
            )
    array(
        "SYS_ALIASES", "(u16,&str,&str,i64,bool)", (row for _, row in sorted(sys_rows))
    )
    (OUT / "metadata.inc.rs").write_text("".join(out))


if __name__ == "__main__":
    main()
