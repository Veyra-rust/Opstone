#!/usr/bin/env python3
"""Export the 5.0.9 M68K selector and typed operand recipes to safe Rust.

The source subset is fixed to the pinned Musashi handlers. Operand pointers
become indices in the instruction's four-element array; byte reads are supplied
by the native bounded reader. An unknown language construct stops generation.
"""
import argparse
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile
from pycparser import c_ast as ast, c_parser
from gen_riscv import ROOT, PIN, clean

OUT = ROOT / "src/m68k/data"
HEADER = "// Generated from Capstone 5.0.9 by tools/stable/gen_m68k.py. See NOTICE.\n"


def scalar_type(t):
    if isinstance(t, ast.Decl) or isinstance(t, ast.Typename):
        return scalar_type(t.type)
    if isinstance(t, ast.TypeDecl):
        return scalar_type(t.type)
    if isinstance(t, ast.IdentifierType):
        return " ".join(t.names)
    if isinstance(t, ast.PtrDecl):
        return scalar_type(t.type) + "*"
    if isinstance(t, ast.ArrayDecl):
        return "array"
    raise ValueError(t)


def field_name(n):
    return {
        "type": "kind",
        "reg": "payload",
        "imm": "payload",
        "cpu_size": "width",
        "fpu_size": "width",
        "Opcode": "id",
    }.get(n, n)


def typespan(t):
    return {
        "int": "i32",
        "unsigned int": "u32",
        "uint32_t": "u32",
        "int16_t": "i16",
        "int8_t": "i8",
        "uint8_t": "u8",
        "uint16_t": "u16",
    }.get(t)


class Recipes:
    def __init__(self, functions):
        self.sigs = {
            f.decl.name: [scalar_type(p) for p in f.decl.type.args.params]
            for f in functions
        }

    def cast(self, s, t):
        if k := typespan(t):
            return f"(({s}) as {k} as i64)"
        return s

    def operand(self, n):
        return "self.ops[" + self.expr(n) + " as usize]"

    def expr(self, n):
        if isinstance(n, ast.ID):
            return {"info": "self", "true": "1", "false": "0", "ext": "self"}.get(
                n.name, n.name
            )
        if isinstance(n, ast.Constant):
            return re.sub(r"[uUlL]+$", "", n.value)
        if isinstance(n, ast.Cast):
            return self.cast(self.expr(n.expr), scalar_type(n.to_type))
        if isinstance(n, ast.BinaryOp):
            a, b = self.expr(n.left), self.expr(n.right)
            if n.op in ("==", "!=", ">", "<", "<=", ">="):
                return f"i64::from(({a}) {n.op} ({b}))"
            if n.op in ("&&", "||"):
                return f"i64::from((({a})!=0) {n.op} (({b})!=0))"
            return f"(({a}) {n.op} ({b}))"
        if isinstance(n, ast.TernaryOp):
            return f"(if {self.expr(n.cond)}!=0 {{ {self.expr(n.iftrue)} }} else {{ {self.expr(n.iffalse)} }})"
        if isinstance(n, ast.UnaryOp):
            a = self.expr(n.expr)
            if n.op == "&":
                return (
                    self.expr(n.expr.subscript)
                    if isinstance(n.expr, ast.ArrayRef)
                    else a
                )
            if n.op == "!":
                return f"i64::from(({a})==0)"
            if n.op == "~":
                return f"!({a})"
            if n.op == "-":
                return f"-({a})"
            raise ValueError(n)
        if isinstance(n, ast.ArrayRef):
            return f"{self.expr(n.name)}[({self.expr(n.subscript)}) as usize]"
        if isinstance(n, ast.StructRef):
            a, b = self.expr(n.name), n.field.name
            if b in ("inst", "extension", "op_size"):
                return a
            if b == "operands":
                return "self.ops"
            if b == "reg_pair":
                return self.operand(n.name)
            if b == "br_disp":
                return self.operand(n.name) + ".branch"
            if b == "mem":
                return self.operand(n.name) + ".mem"
            if isinstance(n.name, ast.ID) and n.name.name not in ("info", "ext"):
                a = self.operand(n.name)
            if b == "type" and a == "self":
                return (
                    "self.size_kind"
                    if isinstance(n.name, ast.StructRef)
                    else "self.cpu"
                )
            if b == "reg_0":
                return a + ".reg0"
            if b == "reg_1":
                return a + ".reg1"
            return a + "." + field_name(b)
        if isinstance(n, ast.FuncCall):
            f = n.name.name
            args = list(n.args.exprs or []) if n.args else []
            vals = [self.expr(a) for a in args]
            if f == "MCInst_setOpcode":
                return "self.id = " + vals[1]
            if f in ("reverse_bits", "reverse_bits_8"):
                t = "u8" if f.endswith("_8") else "u16"
                return f"i64::from(({vals[0]} as {t}).reverse_bits())"
            if f == "make_int_8" or f == "make_int_16":
                return f'i64::from(({vals[0]}) as i{f.split("_")[-1]})'
            if f.startswith(("read_imm_", "peek_imm_")):
                return (
                    "self."
                    + ("read" if f.startswith("read") else "peek")
                    + "("
                    + f.split("_")[-1]
                    + ")"
                )
            if f == "set_insn_group":
                return f"self.groups.push(({vals[1]}) as u8)"
            if f == "instruction_is_valid":
                return f"i64::from(self.valid({vals[1]}))"
            if f == "build_init_op":
                return f'self.init({",".join(vals[1:])})'
            if f == "LIMIT_CPU_TYPES":
                raise ValueError(n)
            if f not in self.sigs:
                raise ValueError(f)
            params = self.sigs[f]
            vals = [self.cast(v, t) for v, t in zip(vals, params) if t != "m68k_info*"]
            if any("self.read(" in v for v in vals):
                return (
                    "{"
                    + "".join(f"let arg_{i}={v};" for i, v in enumerate(vals))
                    + "self."
                    + f
                    + "("
                    + ",".join(f"arg_{i}" for i in range(len(vals)))
                    + ")}"
                )
            return "self." + f + "(" + ",".join(vals) + ")"
        if isinstance(n, ast.InitList):
            return "[" + ",".join(self.expr(x) for x in n.exprs) + "]"
        raise ValueError(type(n).__name__, n)

    def stmt(self, n):
        if isinstance(n, ast.Compound):
            return "{\n" + "\n".join(self.stmt(x) for x in n.block_items or []) + "\n}"
        if isinstance(n, ast.Decl):
            t = scalar_type(n)
            if t == "cs_m68k*":
                return (
                    self.expr(n.init) + ";" if isinstance(n.init, ast.FuncCall) else ""
                )
            if t == "cs_m68k_op":
                return f"let mut {n.name}:super::Slot;"
            if t == "array":
                return f"let {n.name} = {self.expr(n.init)};"
            return (
                f"let mut {n.name}:i64"
                + (" = " + self.cast(self.expr(n.init), t) if n.init else "")
                + ";"
            )
        if isinstance(n, ast.Assignment):
            if isinstance(n.lvalue, ast.ID) and n.lvalue.name == "ext":
                return (
                    self.expr(n.rvalue) + ";"
                    if isinstance(n.rvalue, ast.FuncCall)
                    else ""
                )
            a = self.expr(n.lvalue)
            b = self.expr(n.rvalue)
            if isinstance(n.lvalue, ast.StructRef) and n.lvalue.field.name in (
                "reg",
                "reg_0",
                "reg_1",
            ):
                base = a.rsplit(".", 1)[0]
                method = {"reg": "set_reg", "reg_0": "set_reg", "reg_1": "set_second"}[
                    n.lvalue.field.name
                ]
                return f"{base}.{method}({b});"
            return f"{a} {n.op} {b};"
        if isinstance(n, ast.FuncCall):
            return self.expr(n) + ";"
        if isinstance(n, ast.Return):
            return "return" + (" " + self.expr(n.expr) if n.expr else "") + ";"
        if isinstance(n, ast.If):
            tight = lambda m: (
                self.stmt(m)
                if isinstance(m, ast.Compound)
                else "{" + self.stmt(m) + "}"
            )
            return (
                "if ("
                + self.expr(n.cond)
                + ")!=0 "
                + tight(n.iftrue)
                + (" else " + tight(n.iffalse) if n.iffalse else "")
            )
        if isinstance(n, ast.Switch):
            cases = []
            pending = []
            for c in n.stmt.block_items:
                if not isinstance(c, (ast.Case, ast.Default)):
                    raise ValueError(c)
                pending.append(self.expr(c.expr) if isinstance(c, ast.Case) else "_")
                if not c.stmts:
                    continue
                body = [x for x in c.stmts if not isinstance(x, ast.Break)]
                assert (
                    isinstance(c.stmts[-1], (ast.Return, ast.Break, ast.Compound))
                    or c == n.stmt.block_items[-1]
                ), c
                cases.append(
                    " | ".join(pending)
                    + " => {"
                    + "".join(self.stmt(x) for x in body)
                    + "},"
                )
                pending = []
            if not any(c.startswith("_") for c in cases):
                cases.append("_ => (),")
            return "match " + self.expr(n.cond) + "{\n" + "\n".join(cases) + "\n}"
        if isinstance(n, ast.For):
            # The single indexed operand loop belongs to MOVE16.
            assert n.cond.left.name == "i" and n.cond.right.value == "2"
            return "for i in 0..2 " + self.stmt(n.stmt)
        if isinstance(n, ast.Break):
            return ""
        if isinstance(n, ast.EmptyStatement):
            return ""
        raise ValueError(type(n).__name__, n)

    def function(self, f):
        name = f.decl.name
        args = []
        for p in f.decl.type.args.params:
            t = scalar_type(p)
            if t == "m68k_info*":
                continue
            args.append(
                p.name + ":" + ("[i64;2]" if t == "array" or t == "int*" else "i64")
            )
        return (
            "fn "
            + name
            + "(&mut self"
            + ("," + ",".join(args) if args else "")
            + ")"
            + self.stmt(f.body)
        )


def get_enum(header):
    res = {}
    for enum, body in re.findall(
        r"typedef enum (\w+)\s*\{(.*?)\}", clean(header), re.S
    ):
        value = 0
        for part in body.split(","):
            if not part.strip():
                continue
            x = part.split("=")
            if len(x) > 1:
                value = int(x[1], 0)
            res[x[0].strip()] = value
            value += 1
    return res


def export(repo, directory, ffi):
    get = lambda name: subprocess.check_output(
        ["git", "-C", repo, "show", f"{PIN}:{name}"], text=True
    )
    getarch = lambda name: get("arch/M68K/" + name)
    header = get("include/capstone/m68k.h")
    c = getarch("M68KDisassembler.c")
    constants = get_enum(header)
    # Extract operands after the word reader and before the primary dispatch table.
    parts = c[
        c.index("static void get_with_index_address_mode") : c.index(
            "/* This table is auto-generated. Look"
        )
    ]
    parts = re.sub(
        r"static (?:uint16_t reverse_bits|uint8_t reverse_bits_8|cs_m68k\* build_init_op|void set_insn_group)\(.*?\n\}",
        "",
        parts,
        flags=re.S,
    )
    macros = c[
        c.index("/* Bit Isolation Functions") : c.index(
            "static unsigned int m68k_read_disassembler_16"
        )
    ]
    macros = (
        macros[: macros.index("enum {")]
        + macros[macros.index("/* Extension word formats") :]
    )
    prefix = "typedef int uint32_t, uint8_t, uint16_t, uint64_t, int16_t, int8_t, cs_m68k, cs_m68k_op, m68k_info, m68k_reg, m68k_insn, bool;\n"
    macros += "\n#define LIMIT_CPU_TYPES(info,mask) if (!(info->type & (mask))) {d68000_invalid(info);return;}\n"
    proc = subprocess.run(
        [os.getenv("CC", "cc"), "-E", "-P", "-x", "c", "-"],
        input=prefix + macros + parts,
        text=True,
        capture_output=True,
        check=True,
    )
    ast_ = c_parser.CParser().parse(proc.stdout)
    functions = [f for f in ast_.ext if isinstance(f, ast.FuncDef)]
    gen = Recipes(functions)
    out = [HEADER, "use super::State;", "use super::data::constants::*;"]
    tables = c[
        c.index("static const uint32_t g_3bit_qdata_table") : c.index(
            "/* =========================== UTILITY FUNCTIONS"
        )
    ]
    for name, values in re.findall(
        r"static const \w+ (\w+)\[\d*\] = \{(.*?)\};", tables, re.S
    ):
        out.append(f"const {name}: &[i64] = &[{values}];")
    out.append("impl State<'_> {")
    for f in functions:
        out.append(gen.function(f))
    table = re.findall(
        r"\{ (d\w+), (0x\w+), (0x\w+) \}", getarch("M68KInstructionTable.inc")
    )
    assert len(table) == 65536
    names = sorted({v[0] for v in table})
    out.append("pub(super) fn execute(&mut self, recipe:u16) { match recipe {")
    for i, name in enumerate(names):
        out.append(f"{i}=>self.{name}(),")
    out += ["_=>unreachable!(),", "}}", "}"]
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "recipes.rs").write_text("\n".join(out) + "\n")
    (directory / "primary.bin").write_bytes(
        b"".join(
            struct.pack("<HHH", names.index(n), int(mask, 0), int(value, 0))
            for n, mask, value in table
        )
    )
    (directory / "constants.rs").write_text(
        HEADER
        + "\n".join(f"pub(crate) const {n}:i64={v};" for n, v in constants.items())
        + "\n"
        + f'pub(crate) const INVALID_RECIPE:u16={names.index("d68000_invalid")};\n'
    )
    pr = getarch("M68KInstPrinter.c")
    rust, ffi_names = [HEADER], [HEADER, "use std::ffi::CStr;"]
    for k, values in [
        (
            "REG",
            re.findall(r'"([^"]+)"', pr.split("s_reg_names[] = {")[1].split("};")[0]),
        ),
        (
            "INS",
            re.findall(
                r'"([^"]+)"', pr.split("s_instruction_names[] = {")[1].split("};")[0]
            ),
        ),
        ("GRP", ["", "jump", "", "ret", "", "iret", "", "branch_relative"]),
    ]:
        rust.append(
            f"pub(crate) const {k}:&[&str]=&["
            + ",".join(map(json.dumps, values))
            + "];"
        )
        ffi_names.append(
            f"pub(super) static {k}:&[Option<&CStr>]=&["
            + ",".join("Some(c" + json.dumps(x) + ")" if x else "None" for x in values)
            + "];"
        )
    (directory / "names.rs").write_text("\n".join(rust) + "\n")
    ffi.write_text("\n".join(ffi_names) + "\n")
    print(f"{len(names)} primary handlers across {len(table)} opcode words")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("checkout", type=Path)
    p.add_argument("--check", action="store_true")
    args = p.parse_args()
    assert (
        subprocess.check_output(
            ["git", "-C", args.checkout, "rev-parse", "5.0.9^{commit}"], text=True
        ).strip()
        == PIN
    )
    ffi = ROOT / "capstone-ffi/src/m68k_names.rs"
    if args.check:
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            export(args.checkout, d / "data", d / "names.rs")
            for f in (d / "data").iterdir():
                assert f.read_bytes() == (OUT / f.name).read_bytes(), f.name
            assert (d / "names.rs").read_bytes() == ffi.read_bytes()
    else:
        export(args.checkout, OUT, ffi)
