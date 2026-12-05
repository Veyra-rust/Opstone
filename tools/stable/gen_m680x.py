#!/usr/bin/env python3
"""Extract stable M680X opcode pages, operands, register sizes and access metadata."""
import argparse
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
PIN = "022575848782a4801fd150fdbc927effcbca0864"
OUT = ROOT / "src/m680x"


def main(ref, check):
    def emit(path, contents):
        if check:
            if path.read_text() != contents:
                raise SystemExit(f"out-of-date generated file: {path}")
        else:
            path.write_text(contents)

    def read(file):
        return subprocess.check_output(
            ["git", "-C", ref, "show", f"{PIN}:{file}"], text=True
        )

    def source(file):
        return read("arch/M680X/" + file)

    dis = source("M680XDisassembler.c")
    printer = source("M680XInstPrinter.c")
    header = read("include/capstone/m680x.h")
    reg_ids = re.findall(r"^\s*M680X_REG_(\w+)(?:\s*=\s*0)?,", header, re.M)[:-1]
    ids = re.findall(
        r"\bM680X_INS_(\w+)", header.split("typedef enum m680x_insn")[1].split("}")[0]
    )[:-1]
    regs = {r: i for i, r in enumerate(reg_ids)}
    ins = {r: i for i, r in enumerate(ids)}
    handlers = re.findall(
        r"(\w+)_hid,", dis.split("typedef enum insn_hdlr_id")[1].split("}")[0]
    )

    def names(k):
        return re.findall(
            r'"([^"]+)"', printer.split("s_" + k + "_names", 1)[1].split("};")[0]
        )

    reg_names = names("reg")
    ins_names = names("instruction")
    groups = re.findall(r'\{ M680X_GRP_(\w+),\s*"([^"]+)"', printer)
    assert len(regs) == len(reg_names) == 22 and len(ins) == len(ins_names)
    output = [
        "// Generated from Capstone 5.0.9 by tools/stable/gen_m680x.py. See NOTICE."
    ]
    ffi = output.copy() + ["use std::ffi::CStr;"]
    for tag, nameset in [
        ("INS", ins_names),
        ("REG", reg_names),
        ("GRP", [s for _, s in groups]),
    ]:
        ffi.append(f"pub(super) static {tag}: &[Option<&CStr>] = &[")
        ffi.extend(f"    Some(c{json.dumps(n)})," for n in nameset)
        ffi.append("];")
    emit(ROOT / "capstone-ffi/src/m680x_names.rs", "\n".join(ffi) + "\n")
    for typ, members, name_table in [
        ("Register", regs, reg_names),
        ("InstructionId", ins, ins_names),
    ]:
        output.append(f"impl {typ} {{")
        for n, key in members.items():
            output.append(
                f"    pub const {'ZERO' if n=='0' else n}: Self = Self({key});"
            )
        output.extend(
            [
                "    pub fn name(self) -> Option<&'static str> {",
                "        const NAMES:&[&str] = &["
                + ",".join(map(json.dumps, name_table))
                + "];",
                "        NAMES.get(self.0 as usize).copied()",
                "    }",
                "}",
            ]
        )
    groups = {k: i for i, (k, _) in enumerate(groups)}

    def access(mode):
        assert len(mode) == 4
        return sum("urwm".index(c) << (2 * i) for i, c in enumerate(mode))

    props = []
    src = source("insn_props.inc")
    changed = {
        name: (access(am), re.findall(r"M680X_REG_(\w+)", rs))
        for name, am, rs in re.findall(
            r"\{\s*M680X_INS_(\w+),\s*(\w+),\s*\{([^}]+)\}",
            dis.split("changed_regs[] =")[1].split("};")[0],
        )
    }
    for group, am, r0, r1, cc, update, name in re.findall(
        r"\{ (\w+), (\w+), (\w+), (\w+), (\w+), (\w+) \},\s*// (\w+)", src
    ):
        assert ids[len(props)] == name
        mode, extra = changed.get(name, (0, [])) if update == "true" else (0, [])
        extra = (
            "&["
            + ",".join(
                f"(R::{r},{(mode>>(2*min(j,3)))&3})" for j, r in enumerate(extra)
            )
            + "]"
        )
        props.append(
            f"    Props {{ group:{groups.get(group.removeprefix('M680X_GRP_'),0)}, access:{access(am)}, regs:[R::{r0.removeprefix('M680X_REG_') if r0!='NOR' else 'INVALID'},R::{r1.removeprefix('M680X_REG_') if r1!='NOR' else 'INVALID'}], cc:{cc}, extra:{extra} }},"
        )
    assert len(props) == len(ids)
    output.extend(["static PROPS:&[Props] = &[", *props, "];"])
    # Preserve the first handler's addressing semantics and the optional second handler.
    output.extend(
        [
            "#[derive(Copy,Clone,PartialEq,Eq,Debug)]",
            "enum Handler {" + ",".join(h[0].upper() + h[1:] for h in handlers) + "}",
        ]
    )
    pages = {}
    for inc in re.findall(r'#include "(\w+\.inc)"', dis):
        if inc == "insn_props.inc":
            continue
        for typ, n, body in re.findall(
            r"static const (inst_page\w) (\w+)\[[^\]]*\] = \{(.*?)\};",
            source(inc),
            re.S,
        ):
            cells = {}
            for opc, op, h1, h2 in re.findall(
                r"\{\s*(?:(0x\w+),\s*)?M680X_INS_(\w+),\s*(\w+)_hid,\s*(\w+)_hid\s*\}",
                body,
            ):
                cells[int(opc, 0) if opc else len(cells)] = (op, h1, h2)
            if typ == "inst_page1":
                assert len(cells) == 256, n
            pages[n] = cells
    for cpu in re.findall(r"static const uint8_t g_(\w+)_reg_byte_size", dis):
        raw = dis.split(f"g_{cpu}_reg_byte_size[22] = {{")[1].split("};")[0]
        values = ",".join(re.findall(r"\d+", re.sub("//.*", "", raw)))
        output.append(f"static SIZE_{cpu.upper()}:[u8;22]=[{values}];")
    entries = {("ILLGL", "illgl", "inh"): 0}
    groups_of_pages = {}
    cpus = dis.split("static const cpu_tables g_cpu_tables[] = {")[1].split("};")[0]
    for block in cpus.split("// M680X_CPU_TYPE_")[2:]:
        cpu = block.splitlines()[0].strip()
        page = dict(pages[re.search(r"&(g_\w+_inst_page1_table)", block)[1]])
        for name in re.findall(r"&(g_\w+_inst_overlay_table)", block):
            for k, entry in pages[name].items():
                if page[k][0] == "ILLGL":
                    page[k] = entry
        prefixes = [int(h, 16) for h in re.findall(r"0x([\dA-Fa-f]{2})", block)]
        group = [(0, page)]
        for pref, name in zip(
            prefixes, re.findall(r"&(g_\w+_inst_page[234]_table)", block)
        ):
            group.append((pref, pages[name]))
        names_by_prefix = []
        for pref, entries_dict in group:
            cells = []
            for j in range(256):
                desc = entries_dict.get(j, ("ILLGL", "illgl", "inh"))
                cells.append(str(entries.setdefault(desc, len(entries))))
            key = tuple(cells)
            if key not in groups_of_pages:
                groups_of_pages[key] = f"PAGE_{cpu}_{pref:02X}"
                output.append(
                    f"static {groups_of_pages[key]}:[u16;256]=[{','.join(cells)}];"
                )
            names_by_prefix.append(f"({pref},&{groups_of_pages[key]})")
        sizes = re.search(r"&g_(\w+)_reg_byte_size", block)[1].upper()
        output.append(
            f"static CPU_{cpu}:Tables=Tables{{ pages:&[{','.join(names_by_prefix)}],sizes:&SIZE_{sizes} }};"
        )
    output.append("static ENTRIES: &[Entry]=&[")
    for ident, h1, h2 in entries:
        output.append(
            "    Entry(Id::"
            + ident
            + ",[Handler::"
            + h1[0].upper()
            + h1[1:]
            + ",Handler::"
            + h2[0].upper()
            + h2[1:]
            + "]),"
        )
    output.append("];")
    OUT.mkdir(exist_ok=True)
    emit(OUT / "tables.rs", "\n".join(output) + "\n")
    print(
        f"{len(ids)} names, {len(entries)} opcode recipes, {len(groups_of_pages)} opcode pages"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "checkout", type=Path, nargs="?", default=Path("/Volumes/owc/capstone")
    )
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    main(args.checkout, args.check)
