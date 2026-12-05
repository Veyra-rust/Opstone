#!/usr/bin/env python3
"""Convert pinned SH opcode-selection and operand recipes to safe Rust.

Only the arithmetic, branches, local tables and calls used by the pinned
operand decoders are supported. Unknown constructs fail regeneration.
"""
import argparse
from copy import deepcopy
import json
from pathlib import Path
import re
import subprocess

from pycparser import c_ast as ast, c_parser

PIN = "022575848782a4801fd150fdbc927effcbca0864"
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "src/sh"
TYPES = "int8_t uint8_t int16_t uint16_t int32_t uint32_t int64_t uint64_t cs_mode bool sh_reg sh_insn sh_info cs_detail MCInst sh_dsp_insn sh_dsp_insn_type sh_op_mem_type"
IGNORE = {"MI", "info", "detail"}


def identifier(s):
    return {
        "as": "addr_selector",
        "type": "kind",
        "info": "self",
        "detail": "1_i64",
    }.get(s, s)


def ident_type(t):
    while hasattr(t, "type") and not isinstance(t, ast.IdentifierType):
        t = t.type
    return " ".join(t.names) if isinstance(t, ast.IdentifierType) else ""


class Programs:
    def __init__(self, defs):
        self.functions = {f.decl.name for f in defs if isinstance(f, ast.FuncDef)}

    def condition(self, n):
        if isinstance(n, ast.BinaryOp):
            if n.op in ("<", "<=", "==", "!=", ">=", ">"):
                return f"{self.expr(n.left)} {n.op} {self.expr(n.right)}"
            if n.op in ("&&", "||"):
                return f"({self.condition(n.left)} {n.op} {self.condition(n.right)})"
        if isinstance(n, ast.UnaryOp) and n.op == "!":
            return f"!({self.condition(n.expr)})"
        return f"{self.expr(n)} != 0"

    def expr(self, n):
        if isinstance(n, ast.ID):
            return identifier(n.name)
        if isinstance(n, ast.Constant):
            return re.sub(r"[uUlL]+$", "", n.value)
        if isinstance(n, ast.BinaryOp):
            a, b = self.expr(n.left), self.expr(n.right)
            op = n.op
            if op in ["==", "!=", "<", "<=", ">", ">="]:
                return f"i64::from({a} {op} {b})"
            if op in ["&&", "||"]:
                return f"i64::from(({a}) != 0 {op} ({b}) != 0)"
            return f"({a} {op} {b})"
        if isinstance(n, ast.TernaryOp):
            return f"(if {self.condition(n.cond)} {{ {self.expr(n.iftrue)} }} else {{ {self.expr(n.iffalse)} }})"
        if isinstance(n, ast.UnaryOp):
            v = self.expr(n.expr)
            if n.op == "!":
                return f"i64::from(({v}) == 0)"
            if n.op in ["-", "~"]:
                return f"({'!' if n.op=='~' else '-'}{v})"
        if isinstance(n, ast.ArrayRef):
            return f"{self.expr(n.name)}[({self.expr(n.subscript)}) as usize]"
        if isinstance(n, ast.StructRef):
            x = self.expr(n.name)
            if x == "self" and n.field.name == "op":
                return "self"
            return f"{x}.{identifier(n.field.name)}"
        if isinstance(n, ast.Cast):
            return self.expr(n.expr)
        if isinstance(n, ast.Assignment):
            l = self.expr(n.lvalue)
            r = self.expr(n.rvalue)
            return f"{{{l} {n.op} {r}; {l}}}"
        if isinstance(n, ast.FuncCall):
            name = n.name.name
            vals = (
                [
                    self.expr(a)
                    for a in n.args.exprs
                    if not (isinstance(a, ast.ID) and a.name in IGNORE)
                ]
                if n.args
                else []
            )
            if name == "ARR_SIZE":
                return f"({vals[0]}.len() as i64)"
            if name == "MCInst_setOpcode":
                return "self.opcode = " + vals[0]
            if name == "set_groups":
                return f"self.groups.extend([{','.join(vals[1:])}].map(|v|v as u8))"
            if name in ["lookup_regs", "lookup_insn"]:
                return f"lookup({','.join(vals)})"
            meth = name in self.functions or name in (
                "set_reg_n",
                "set_mem_n",
                "set_reg",
                "set_mem",
                "set_imm",
                "regs_read",
                "regs_write",
                "regs_rw",
            )
            return ("self." if meth else "") + name + "(" + ",".join(vals) + ")"
        raise ValueError(n)

    def init(self, n):
        if isinstance(n, ast.InitList):
            return "[" + ",".join(self.init(v) for v in n.exprs) + "]"
        return self.expr(n)

    def decl(self, n):
        if isinstance(n.type, ast.ArrayDecl):
            a = n.init
            if isinstance(a.exprs[0], ast.InitList):
                typ = f"[i64;{len(a.exprs[0].exprs)}]"
            else:
                typ = "i64"
            return f"const {n.name}: &[{typ}] = &{self.init(a)};"
        return (
            f"let mut {identifier(n.name)}:i64"
            + (f" = {self.expr(n.init)}" if n.init else " = 0")
            + ";"
        )

    def body(self, n):
        if n is None:
            return ""
        if isinstance(n, ast.Compound):
            return "\n".join(self.body(i) for i in n.block_items or [])
        if isinstance(n, ast.Decl):
            return self.decl(n)
        if isinstance(n, ast.Assignment):
            target = self.expr(n.lvalue)
            r = self.expr(n.rvalue)
            if target in self.unsigned32:
                expr = r if n.op == "=" else f"{target} {n.op[:-1]} ({r})"
                return f"{target} = ({expr}) as u32 as i64;"
            return f"{target} {n.op} {r};"
        if isinstance(n, ast.If):
            s = f"if {self.condition(n.cond)} {{\n{self.body(n.iftrue)}\n}}"
            if n.iffalse:
                s += f" else {{\n{self.body(n.iffalse)}\n}}"
            return s
        if isinstance(n, ast.Return):
            return "return" + (" " + self.expr(n.expr) if n.expr else "") + ";"
        if isinstance(n, ast.Switch):
            cases = n.stmt.block_items
            lines = [f"match {self.expr(n.cond)} {{"]
            for j, case in enumerate(cases):
                assert isinstance(case, (ast.Case, ast.Default)), case
                stmts = []
                for c in cases[j:]:
                    for stmt in c.stmts or []:
                        if isinstance(stmt, ast.Break):
                            break
                        stmts.append(self.body(stmt))
                        if isinstance(stmt, ast.Return):
                            break
                    else:
                        continue
                    break
                key = self.expr(case.expr) if isinstance(case, ast.Case) else "_"
                lines.extend([f"{key} => {{", *stmts, "},"])
            if not any(isinstance(c, ast.Default) for c in cases):
                lines.append("_=>(),")
            return "\n".join(lines + ["}"])
        if isinstance(n, ast.ExprList):
            return "\n".join(self.body(x) for x in n.exprs)
        if isinstance(n, ast.EmptyStatement):
            return ""
        if isinstance(n, ast.UnaryOp) and n.op in ["p++", "p--"]:
            return f"{self.expr(n.expr)} {'+=' if n.op=='p++' else '-='} 1;"
        if isinstance(n, ast.FuncCall):
            if n.args and any(isinstance(a, ast.Assignment) for a in n.args.exprs):
                n = deepcopy(n)
                writes = []
                for pos, arg in enumerate(n.args.exprs):
                    if isinstance(arg, ast.Assignment):
                        writes.append(self.body(arg))
                        n.args.exprs[pos] = arg.lvalue
                return "\n".join(writes + [self.expr(n) + ";"])
            return self.expr(n) + ";"
        raise ValueError(n)

    def fn(self, f):
        d = f.decl
        self.unsigned32 = set()

        class Collect(ast.NodeVisitor):
            def visit_Decl(c, n):
                if ident_type(n.type) == "uint32_t":
                    self.unsigned32.add(n.name)

        Collect().visit(f.body)
        args = [p.name for p in d.type.args.params if p.name not in IGNORE]
        ret = "" if ident_type(d.type) == "void" else "->i64"
        scope = (
            "pub(super) "
            if d.name in ("decode_long", "decode_dsp_p", "decode_dsp_s", "decode_dsp_d")
            else ""
        )
        return (
            f"impl State {{ {scope}fn {d.name}(&mut self,{','.join('mut '+identifier(a)+':i64' for a in args)}){ret}{{\n"
            + self.body(f.body)
            + "\n} }"
        )


def main(ref, check):
    def read(file):
        return subprocess.check_output(
            ["git", "-C", ref, "show", f"{PIN}:{file}"], text=True
        )

    def emit(p, v):
        if check:
            if p.read_text() != v:
                raise SystemExit(f"out-of-date {p}")
        else:
            p.write_text(v)

    src = read("arch/SH/SHDisassembler.c")
    printer = read("arch/SH/SHInstPrinter.c")
    hdr = re.sub(r"//[^\n]*|/\*.*?\*/", "", read("include/capstone/sh.h"), flags=re.S)
    consts = {
        "read": 0,
        "write": 1,
        "none": 0,
        "shfpu": 1,
        "shdsp": 2,
        "MCDisassembler_Fail": 0,
        "MCDisassembler_Success": 1,
        "false": 0,
        "true": 1,
    }
    groups = {}
    for block, typ in re.findall(
        r"typedef enum(?:\s+\w+)?\s*\{([^}]+)\}\s*(\w+);", hdr
    ):
        value = -1
        rows = {}
        for entry in block.split(","):
            if not entry.strip():
                continue
            k, *val = entry.strip().split("=")
            k = k.strip()
            value = int(val[0], 0) if val else value + 1
            rows[k] = value
        groups[typ] = rows
        consts.update(rows)
    for n, s in enumerate(("ALL", "SH2", "SH2A", "SH3", "SH4", "SH4A"), 1):
        consts["ISA_" + s] = n
    for n, s in enumerate(("SH2", "SH2A", "SH3", "SH4", "SH4A", "SHFPU", "SHDSP"), 1):
        consts["CS_MODE_" + s] = 1 << n
    consts.update(
        {k: i for i, k in enumerate(("f_se", "f_sf", "f_sx", "f_sy", "f_dg", "f_du"))}
    )
    head = "// Generated by tools/stable/gen_sh.py from Capstone 5.0.9. See NOTICE.\n"

    def names(name):
        return re.findall(
            r'"([^"]+)"', printer.split(name + "[] = {")[1].split("};")[0]
        )

    regnames = names("s_reg_names")
    ids = names("s_insn_names")
    dsp = names("s_dsp_insns")
    mapping = dict(re.findall(r'\{ (SH_GRP_\w+) *,\s*"([^"]+)"', printer))
    group_names = [
        mapping.get(k) for k in groups["sh_insn_group"] if k != "SH_GRP_ENDING"
    ]
    outs = [head]
    ffi = [head, "use std::ffi::CStr;"]
    for typ, cs, prefix, key, table in [
        ("Register", "sh_reg", "SH_REG_", "REG", regnames),
        ("InstructionId", "sh_insn", "SH_INS_", "INS", ids),
    ]:
        outs.append("impl " + typ + " {")
        for k, v in groups[cs].items():
            if not k.endswith("ENDING"):
                outs.append(
                    f"    pub const {k.removeprefix(prefix).upper()}: Self = Self({v});"
                )
        outs.extend(
            [
                "    pub fn name(self)->Option<&'static str> {",
                "        ["
                + ",".join(map(json.dumps, table))
                + "].get(self.0 as usize).copied()",
                "    }",
                "}",
            ]
        )
    for key, table in zip(("REG", "INS", "GRP"), (regnames, ids, group_names)):
        ffi.append(
            "pub(super) static "
            + key
            + ": &[Option<&CStr>]=&["
            + ",".join(
                "None" if v is None else "Some(c" + json.dumps(v) + ")" for v in table
            )
            + "];"
        )
    outs.append("const DSP_NAMES:&[&str]=&[" + ",".join(map(json.dumps, dsp)) + "];")
    emit(OUT / "ids.rs", "\n".join(outs) + "\n")
    emit(ROOT / "capstone-ffi/src/sh_names.rs", "\n".join(ffi) + "\n")
    top = src.split("static const struct ri_list ldc_stc_regs", 1)[1].split(
        "static sh_insn lookup_insn", 1
    )[0]
    tail = src.split("static sh_reg opSTCsrc", 1)[1].split(
        "static bool sh_disassemble", 1
    )[0]
    text = (
        "".join("typedef int " + t + ";\n" for t in TYPES.split())
        + "static const struct ri_list ldc_stc_regs"
        + top
        + "static sh_reg opSTCsrc"
        + tail
    )
    text = re.sub(r"^#include .*", "", text, flags=re.M)
    cpp = subprocess.check_output(
        ["cc", "-E", "-P", "-x", "c", "-"], input=text, text=True
    )
    allnodes = c_parser.CParser().parse(cpp).ext
    gen = Programs(allnodes)
    cmds = [
        head,
        "#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_variables, unused_mut, dead_code, unreachable_code, clippy::all)]",
        "use super::{State,lookup,isalevel};",
    ]
    for k, v in consts.items():
        if k in ("false", "true"):
            continue
        cmds.append(f"const {k}:i64={v};")
    for n in allnodes:
        if isinstance(n, ast.FuncDef):
            cmds.append(gen.fn(n))
        elif isinstance(n, ast.Decl) and isinstance(n.type, ast.ArrayDecl):
            cmds.append(gen.decl(n))
    table = re.findall(
        r"\b(?:op\w+|NULL)\b",
        re.sub(
            "//[^\n]+",
            "",
            read("arch/SH/SHInsnTable.inc").split("= {")[1].split("};")[0],
        ),
    )
    assert len(table) == 256
    cmds.append(
        "pub(super) fn scalar(s:&mut State,code:i64,address:i64,mode:i64)->bool { let slot=if (0x8000..0xf000).contains(&(code & 0xf000)) {code>>8} else {(code>>8&0xf0)|(code&15)}; (match slot {"
    )
    for name in sorted(set(table) - {"NULL"}):
        cmds.append(
            "|".join(str(n) for n, f in enumerate(table) if f == name)
            + f"=>s.{name}(code,address,mode),"
        )
    cmds.append("_=>0})!=0}")
    raw = (
        "\n".join(cmds)
        .replace(" = true;", " = 1;")
        .replace(" = false;", " = 0;")
        .replace("|= true;", "|= 1;")
        + "\n"
    )
    lines = []
    indent = 0
    for line in raw.splitlines():
        if line.startswith("}"):
            indent -= 1
        lines.append("    " * indent + line)
        indent += line.count("{") - line.count("}") + int(line.startswith("}"))
    assert indent == 0
    emit(OUT / "program.rs", "\n".join(lines) + "\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument(
        "checkout", type=Path, nargs="?", default=Path("/Volumes/owc/capstone")
    )
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    main(a.checkout, a.check)
