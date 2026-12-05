#!/usr/bin/env python3
"""Extract canonical and alias printer recipes from the pinned ARM64 5.0.9 asm writer."""
import argparse
import ast
import json
import os
from pathlib import Path
import re
import subprocess
import struct
import tempfile

from gen_riscv import PIN, ROOT
from legacy_tables import enum_values

OUT = ROOT / "capstone-ffi/src/callback_print/aarch64/generated.rs"


def generate(tree):
    def read(name):
        return subprocess.check_output(
            ["git", "-C", tree, "show", f"{PIN}:arch/AArch64/AArch64{name}.inc"],
            text=True,
        )

    asm = read("GenAsmWriter")
    info = read("GenInstrInfo")
    names = enum_values(info, "AArch64")
    size = names["INSTRUCTION_LIST_END"]
    # Different scalable-vector alias methods consume the same register class with
    # different printed element widths. Preserve that distinction in the matcher.
    asm = re.sub(
        r"printSVERegOp\(MI, ([^,]+), (OS?), '([bhsdq])'\)",
        lambda m: f"printSVERegOp{m[3].upper()}(MI, {m[1]}, {m[2]})",
        asm,
    )
    canonical = asm[
        asm.index("static uint64_t getMnemonic") : asm.index("#ifdef PRINT_ALIAS_INSTR")
    ]
    canonical = canonical.replace(
        "AsmStrs+(Bits & 16383)-1", '(Bits & 16383) ? AsmStrs+(Bits & 16383)-1 : ""'
    )
    prefix = [
        "#include <stdio.h>",
        "#include <stdint.h>",
        "#define GET_INSTRINFO_ENUM",
        info,
        "typedef unsigned MCInst,SStream;",
        "#define MCInst_getOpcode(M) (*(M))",
        "#define SStream_concat0(O,s) fputs(s,stdout)",
    ]
    for f in sorted(
        set(
            re.findall(
                r"\b(print\w+|arm64_op_\w+|set_mem_access|set_sme_index|op_addImm)\(",
                canonical,
            )
        )
        - {"printInstruction"}
    ):
        code = 'fputs("@' + f[5:] + '@",stdout)' if f.startswith("print") else "(void)0"
        prefix.append(f"#define {f}(...) {code}")
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / "program.c"
        exe = Path(tmp) / "program"
        src.write_text(
            "\n".join(prefix)
            + "\n"
            + canonical
            + f"\nint main(void){{for(unsigned i=0;i<{size};i++){{printInstruction(&i,0);putchar(10);}}}}"
        )
        subprocess.run([os.getenv("CC", "cc"), "-O2", src, "-o", exe], check=True)
        real = subprocess.check_output([exe], text=True).splitlines()
    assert len(real) == size

    def table(name):
        return re.search(r"\b" + name + r"\[\] = \{(.*?)\};", asm, re.S)[1]

    custom = {
        int(k): f
        for k, f in re.findall(
            r"case (\d+):\s*print(\w+)\(MI, OpIdx, OS",
            asm[asm.rindex("static void printCustomAliasOperand") :],
        )
    }
    strings = "".join(
        ast.literal_eval(s)
        for s in re.findall(
            r'("[^"\n]*")',
            asm.split("static const char AsmStrings[] =")[1].split(";")[0],
        )
    )
    starts = [
        int(x) for x in re.findall(r"\{(\d+), \d+, \d+, \d+ \}", table("Patterns"))
    ]

    def alias(off):
        v = strings[off:].split("\0")[0]
        v = re.sub(
            r"\$\xff(.)(.)", lambda m: "@" + custom[ord(m[2]) - 1] + "@", v, flags=re.S
        )
        return re.sub(r"\$(.)", "@Operand@", v, flags=re.S)

    choices = [[] for _ in real]
    for n, i, l in re.findall(
        r"\{AArch64_(\w+), (\d+), (\d+) \}", table("OpToPatterns")
    ):
        choices[names[n]] = [
            (alias(starts[j]), starts[j] + 1) for j in range(int(i), int(i) + int(l))
        ]
    # SStream_concat0 copies literal bytes while SStream_concat calls the application's formatter.
    # Whitespace separating mnemonic and operands occupies one byte in both generated writers.
    programs = {}
    order = {}

    def program(s):
        parts = tuple(
            ("H", m[1]) if m[1] else ("L", m[2].replace("\t", " "))
            for m in re.finditer(r"@(\w+)@|([^@]+)", s)
        )
        return programs.setdefault(parts, len(programs))

    indices = []
    for a, c in zip(choices, real, strict=True):
        refs = tuple(dict.fromkeys((program(s), off) for s, off in a + [(c, 0)]))
        indices.append(order.setdefault(refs, len(order)))
    helpers = sorted({s for p in programs for k, s in p if k == "H"})
    tokens = {}
    choices = [None] * len(order)
    for key, i in order.items():
        choices[i] = key
    blob = bytearray()

    def put(rows):
        off = [0]
        flat = []
        for row in rows:
            flat.extend(row)
            off.append(len(flat))
        assert off[-1] <= 65535 and max(flat, default=0) <= 65535
        start = len(blob)
        blob.extend(struct.pack("<" + "H" * len(off), *off))
        data = len(blob)
        blob.extend(struct.pack("<" + "H" * len(flat), *flat))
        return start, data

    ci, cd = put([v for row in choices[k] for v in row] for k in indices)
    pi, pd = put(
        [tokens.setdefault(key, len(tokens)) for key in row] for row in programs
    )
    alias_strings = len(blob)
    blob.extend(strings.encode("latin-1") + b"\0")
    lines = [
        "// Generated from Capstone 5.0.9 by tools/stable/gen_arm64_callbacks.py. See NOTICE.",
        "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
        "pub(super) enum Helper {",
        *[f"    {h}," for h in helpers],
        "}",
        "#[derive(Clone, Copy, Debug)]",
        "pub(super) enum Part { L(&'static str), H(Helper) }",
        "use Part::{L,H};",
        f"pub(super) const ALIAS_STRINGS: usize = {alias_strings};",
        f"pub(super) const CHOICES: (usize,usize) = ({ci},{cd});",
        f"pub(super) const PROGRAMS: (usize,usize) = ({pi},{pd});",
        "#[rustfmt::skip]",
        "pub(super) static TOKENS: &[Part] = &[",
    ]
    lines += [
        "    "
        + ("H(Helper::" + s + ")" if k == "H" else "L(" + json.dumps(s) + ")")
        + ","
        for k, s in tokens
    ]
    return {
        OUT: ("\n".join(lines) + "\n];\n").encode(),
        OUT.with_name("programs.bin"): bytes(blob),
    }


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("reference", type=Path)
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    for path, data in generate(a.reference).items():
        if a.check:
            if path.read_bytes() != data:
                p.exit(1, f"{path} differs\n")
        else:
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_bytes(data)
