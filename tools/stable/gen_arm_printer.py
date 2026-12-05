#!/usr/bin/env python3
"""Extract ARM operand printer families from the Capstone 5.0.9 assembly writer."""
import argparse
import ast
import os
from pathlib import Path
import re
import subprocess
import tempfile

PIN = "022575848782a4801fd150fdbc927effcbca0864"
ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "capstone-ffi/src/callback_print/arm_layout.rs"


def generate(repo):
    asm = subprocess.check_output(
        ["git", "-C", repo, "show", PIN + ":arch/ARM/ARMGenAsmWriter.inc"], text=True
    )
    body = asm[
        asm.index("static void printInstruction") : asm.index(
            "#ifdef PRINT_ALIAS_INSTR"
        )
    ]
    body = body[: body.index("\n}", body.index("// Emit the opcode")) + 2]
    macros = sorted(set(re.findall(r"\b(print\w+)\(MI", body)))
    n = len(
        re.findall(
            r"^\s*\d+U,\s*//", body.split("OpInfo0[] = {")[1].split("};")[0], re.M
        )
    )
    stub = [
        "#include <stdio.h>",
        "#include <stdint.h>",
        "typedef unsigned MCInst; typedef int SStream;",
        "#define MCInst_getOpcode(p) (*(p))",
        "#define SStream_concat0(s,t) fputs(t,stdout)",
    ]
    for m in macros:
        stub.append(f'#define {m}(...) fputs("@{m[5:]}@",stdout)')
    for m in [
        "ARM_addReg",
        "ARM_addUserMode",
        "ARM_addVectorDataSize",
        "ARM_addVectorDataType",
        "op_addImm",
        "set_mem_access",
    ]:
        stub.append(f"#define {m}(...) ((void)0)")
    body = body.replace(
        "SStream_concat0(O, AsmStrs+(Bits & 4095)-1);",
        "if (!(Bits & 4095)) return; SStream_concat0(O, AsmStrs+(Bits & 4095)-1);",
    )
    with tempfile.TemporaryDirectory() as tmp:
        c = Path(tmp) / "layout.c"
        exe = Path(tmp) / "layout"
        c.write_text(
            "\n".join(stub)
            + "\n"
            + body
            + f"\nint main(void){{for(unsigned i=0;i<{n};++i){{printInstruction(&i,0);putchar(0);}}}}"
        )
        subprocess.run([os.getenv("CC", "cc"), "-std=c11", c, "-o", exe], check=True)
        layouts = subprocess.check_output([exe]).decode().split("\0")[:-1]
    families = {
        "COMMA_MEMORY": (
            "AddrModeImm12Operand",
            "T2AddrModeImm8Operand",
            "T2AddrModeImm8s4Operand",
        ),
        "SIGN_MEMORY": (
            "AddrMode2Operand",
            "AddrMode2OffsetOperand",
            "AddrMode3OffsetOperand",
            "PostIdxImm8Operand",
            "PostIdxImm8s4Operand",
        ),
        "COMMA_SIGN_MEMORY": (
            "AddrMode3Operand",
            "AddrMode5Operand",
            "AddrMode5FP16Operand",
        ),
        "BITFIELD": ("BitfieldInvMaskImmOperand",),
        "COMBINED_SHIFT": ("ShiftImmOperand", "PKHLSLShiftImm", "PKHASRShiftImm"),
        "CONSTANT_ROTATE": ("RotImmOperand",),
        "BARRIER": ("MemBOption", "TraceSyncBOption", "InstSyncBOption"),
        "MODIFIED": ("ModImmOperand",),
        "WIDE": ("NEONModImmOperand",),
        "LANE": ("VectorIndex",),
        "PLAIN_LANE": ("NoHashImmediate",),
        "COPTION": ("CoprocOptionImm",),
        "CPNUM": ("CImmediate", "PImmediate"),
        "NEG_ZERO": (
            "AdrLabelOperand",
            "T2AddrModeImm8OffsetOperand",
            "T2AddrModeImm8s4OffsetOperand",
        ),
        "FIXED_IMMEDIATE": (),
        "VECTOR_MAPPING": tuple(
            h[5:]
            for h in macros
            if h.startswith("printVectorList") and h != "printVectorListOne"
        ),
        "FLOAT": ("FPImmOperand",),
        "TABLE_BRANCH_HALFWORD": ("AddrModeTBH",),
        "SHIFT_DECIMAL": (
            "T2AddrModeSoRegOperand",
            "SORegImmOperand",
            "T2SOOperand",
            "AddrMode2OffsetOperand",
            "AddrMode2Operand",
        ),
    }
    header = "// Generated from ARMGenAsmWriter.inc at Capstone 5.0.9. See NOTICE.\n"
    rows = []
    for t in layouts:
        groups = set(re.findall(r"@(\w+)@", t))
        mask = sum(
            1 << i
            for i, (name, helpers) in enumerate(families.items())
            if (
                groups.intersection(helpers)
                or (name == "FIXED_IMMEDIATE" and re.search(r"#\d+", t))
            )
        )
        rows.append(mask)
    for i, name in enumerate(families):
        header += f"pub(super) const {name}:u32=1<<{i};\n"
    names = re.findall(
        r"^\s*\d+U,\s*// (\w+)", body.split("OpInfo0[] = {")[1].split("};")[0], re.M
    )
    alias_body = asm.split("static bool printAliasInstr(MCInst *MI, SStream *OS)\n{")[1]
    entries = []
    for opcode, rules in re.findall(
        r"case ARM_(\w+):(.*?)(?=case ARM_|return false;\s*})", alias_body, re.S
    ):
        for literal in re.findall(r'AsmString = ("[^"]+");', rules):
            raw = ast.literal_eval(literal).encode("latin-1")
            stem = raw.split(b"$")[0].decode("ascii")
            entries.append((names.index(opcode), stem, raw))
    assert entries
    header += "#[rustfmt::skip]\npub(super) const ALIASES: &[(u16, &str, &[u8])]=&[\n"
    for uid, stem, raw in sorted(set(entries), key=lambda t: (t[0], -len(t[1]), t[2])):
        header += f'    ({uid},"{stem}",&[' + ",".join(map(str, raw)) + "]),\n"
    header += "];\n"
    return (
        header
        + "#[rustfmt::skip]\npub(super) const OPCODES:&[u32]=&[\n"
        + "".join(
            "    " + ",".join(map(str, rows[i : i + 25])) + ",\n"
            for i in range(0, len(rows), 25)
        )
        + "];\n"
    )


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("checkout", type=Path)
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    result = generate(a.checkout)
    if a.check:
        raise SystemExit(
            0 if DEST.read_text() == result else "generated ARM printer families differ"
        )
    DEST.write_text(result)
