#!/usr/bin/env python3
"""Extract AArch32 register and immediate SIMD recipes from pinned LLVM/Capstone tables."""
import argparse
from itertools import groupby
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

from gen_decode import validate_bytecode
from gen_mode_ids import PIN, ROOT, enum

OUT = ROOT / "src/arm/simd"
TABLES = (
    "NEONData32",
    "NEONDup32",
    "v8NEON32",
    "v8Crypto32",
    "VFP32",
    "VFPV832",
    "MVE32",
)
BYTECODES = (
    "ExtractField",
    "FilterValue",
    "CheckField",
    "CheckPredicate",
    "Decode",
    "TryDecode",
    "SoftFail",
    "Fail",
)


def feature_masks(decoder, read):
    # Evaluate the original feature policy once, outside the library. The names
    # of the CS_MODE flags only need distinct bits in this temporary evaluator.
    policy = read("ARMDisassemblerExtension.c").split("bool ARM_getFeatureBits(", 1)[1]
    body = decoder.split("static bool checkDecoderPredicate(", 1)[1].split("\n}", 1)[0]
    cases = sorted(
        (int(i), expr)
        for i, expr in re.findall(r"case (\d+):\s+return (.*?);", body, re.S)
    )
    assert [n for n, _ in cases] == list(range(len(cases)))
    sub = read("ARMGenSubtargetInfo.inc")
    program = [
        "#include <stdbool.h>",
        "#include <stdio.h>",
        "#define GET_SUBTARGETINFO_ENUM",
        sub,
        "enum {CS_MODE_THUMB=1, CS_MODE_MCLASS=2, CS_MODE_V8=4};",
        "bool ARM_getFeatureBits(" + policy,
        "int main(void) {",
    ]
    for _, expr in cases:
        expr = expr.replace("Inst->csh->mode", "mode")
        program.append(
            "  { unsigned mask=0; for(unsigned mode=0; mode<8; mode++) {"
            f"if ({expr}) mask |= 1u << mode;" + "} putchar(mask); }"
        )
    with tempfile.TemporaryDirectory() as tmp:
        c, exe = Path(tmp) / "features.c", Path(tmp) / "features"
        c.write_text("\n".join(program + ["}"]))
        subprocess.run(
            [os.environ.get("CC", "cc"), "-std=c99", c, "-o", exe], check=True
        )
        return subprocess.check_output([exe])


def extractors(decoder):
    raw = decoder.split("#define DecodeToMCInst(", 1)[1].split(
        "#define DecodeInstruction(", 1
    )[0]
    methods = {}
    for name, body in re.findall(r"case (\d+): (.*?)return S;", raw, re.S):
        args = []
        pieces = []
        for line in body.replace("\\", "").splitlines():
            line = line.strip()
            if not line or line == "tmp = 0x0;":
                pieces = []
                continue
            extract = re.fullmatch(
                r"tmp (?:=|\|=) fieldname\(insn, (\d+), (\d+)\)(?: << (\d+))?;", line
            )
            if extract:
                a, b, c = extract.groups()
                pieces.append((int(a), int(b), int(c or 0)))
                continue
            call = re.fullmatch(
                r"if \(!Check\(&S, Decode(\w+)\(MI, tmp, Address, Decoder\)\)\).*", line
            )
            if call:
                helper = call[1].removesuffix("RegisterClass")
            elif line == "MCOperand_CreateImm0(MI, tmp);":
                helper = "Immediate"
            else:
                break
            args.append((helper, tuple(pieces)))
            pieces = []
        else:
            methods[int(name)] = args
    return methods


def recipe_pattern(numbers):
    """Combine adjacent recipe numbers in the generated Rust match."""
    parts = []
    for _, group in groupby(enumerate(map(int, numbers)), key=lambda x: x[1] - x[0]):
        run = [n for _, n in group]
        parts.append(str(run[0]) if len(run) == 1 else f"{run[0]}..={run[-1]}")
    return " | ".join(parts)


def vfp_qpr_guards(methods, recipes):
    """A QPR decoder rejects odd D-register numbers. Recover those tests from the recipes."""
    groups = {}
    for recipe in sorted(recipes):
        forbidden = 0
        for helper, pieces in methods.get(recipe, ()):
            if helper == "QPR":
                for offset, _, shift in pieces:
                    if shift == 0:
                        forbidden |= 1 << offset
        if forbidden:
            groups.setdefault(forbidden, []).append(str(recipe))
    lines = [
        "pub(super) fn valid_vfp_qregs(recipe: usize, word: u32) -> bool {",
        "    let forbidden = match recipe {",
    ]
    for mask, numbers in groups.items():
        lines.append(f"        {recipe_pattern(numbers)} => 0x{mask:08x},")
    return lines + ["        _ => 0,", "    };", "    word & forbidden == 0", "}"]


def mve_register_guards(methods, recipes, decoder):
    """MVE vector registers are Q0..Q7 and odd GPR pairs end at R11."""
    # Some decoders take the whole instruction rather than pre-extracted fields.
    # Their register and FP condition restrictions come from ARMDisassembler.c.
    lowered = dict(methods)
    section = decoder.split("#define DecodeToMCInst(", 1)[1].split(
        "#define DecodeInstruction(", 1
    )[0]
    for ordinal, body in re.findall(r"case (\d+): (.*?)return S;", section, re.S):
        recipe = int(ordinal)
        if "DecodeMVEVADCInstruction(" in body:
            lowered[recipe] = [("MQPR", ((bit, 1, 3),)) for bit in (22, 7, 5)]
        cmp = re.search(
            r"DecodeMVEVCMP_([01])_DecodeRestricted(\w+)PredicateOperand", body
        )
        if cmp:
            scalar = cmp[1] == "1"
            args = [] if scalar else [("MQPR", ((5, 1, 4),))]
            if cmp[2] == "FP":
                args.append(
                    (
                        "RestrictedFPPredicateOperand",
                        ((5 if scalar else 0, 1, 1), (12, 1, 2)),
                    )
                )
            lowered[recipe] = args
    groups = {}
    for recipe in sorted(recipes):
        forbidden = 0
        tests = set()
        for helper, pieces in lowered.get(recipe, ()):
            if helper == "MQPR":
                for offset, width, shift in pieces:
                    for bit in range(width):
                        if bit + shift >= 3:
                            forbidden |= 1 << (offset + bit)
            elif helper == "RestrictedFPPredicateOperand":
                # Values 2/3 are reserved. Their b2:b1 is 01.
                bits = {
                    shift + bit: offset + bit
                    for offset, width, shift in pieces
                    for bit in range(width)
                }
                mask = (1 << bits[1]) | (1 << bits[2])
                tests.add(f"word & 0x{mask:x} != 0x{1 << bits[1]:x}")
            elif helper == "tGPROdd":
                # Each encoded pair index expands to an even GPR before the
                # operand decoder adds one. Indices 6 and 7 exceed R11.
                [(offset, width, shift)] = pieces
                assert width == 3 and shift == 1
                tests.add(f"((word >> {offset}) & 7) <= 5")
        if forbidden:
            tests.add(f"word & 0x{forbidden:08x} == 0")
        if tests:
            groups.setdefault(" && ".join(sorted(tests)), []).append(str(recipe))
    lines = [
        "pub(super) fn valid_mve_regs(recipe: usize, word: u32) -> bool {",
        "    match recipe {",
    ]
    for test, numbers in groups.items():
        lines.append(f"        {recipe_pattern(numbers)} => {test},")
    return lines + ["        _ => true,", "    }", "}"]


def ties(read):
    src = read("ARMGenInstrInfo.inc")
    infos = {
        int(n): re.findall(r"\{ ([^{}]+) \}", expr)
        for n, expr in re.findall(r"/\* (\d+) \*/ (\{ [^\n]+)", src)
    }
    result = {}
    for n, offset, uid in re.findall(
        r"\{ (\d+), &ARMDescs\.OperandInfo\[(\d+)\] \},\s+// Inst #(\d+)", src
    ):
        result[int(uid)] = {
            k: int(m[1])
            for k, x in enumerate(infos[int(offset)][: int(n)])
            if (m := re.search(r"CONSTRAINT_MCOI_TIED_TO\((\d+)\)", x))
        }
    return result


def main(checkout):
    def read(name):
        return subprocess.check_output(
            ["git", "-C", checkout, "show", f"{PIN}:arch/ARM/{name}"], text=True
        )

    decoder = read("ARMGenDisassemblerTables.inc")
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "features.bin").write_bytes(feature_masks(decoder, read))
    leaves = {}
    vfp_recipes = set()
    mve_recipes = set()
    for table in TABLES:
        section = decoder.split(f"DecoderTable{table}[] = {{", 1)[1].split("};", 1)[0]
        clean = re.sub(r"/\*.*?\*/|//[^\n]*", "", section)
        stream = bytes(
            BYTECODES.index(t[8:]) + 1 if t.startswith("MCD_OPC_") else int(t)
            for item in clean.split(",")
            if (t := item.strip())
        )
        validate_bytecode(list(stream), 65536, 65536)
        (OUT / (table + ".bin")).write_bytes(stream)
        for match in re.finditer(
            r"MCD_OPC_(?:Try)?Decode, ([\d, ]+).*?// Opcode: (\w+)", section
        ):
            raw = [int(n) for n in re.findall(r"\d+", match[1])]
            numbers = []
            value = 0
            shift = 0
            for byte in raw:
                value |= (byte & 127) << shift
                if byte < 128:
                    numbers.append(value)
                    value = 0
                    shift = 0
                else:
                    shift += 7
            if table == "MVE32":
                mve_recipes.add(numbers[1])
            if table in ("VFP32", "VFPV832"):
                vfp_recipes.add(numbers[1])
            if table != "VFP32":  # Scalar VFP has its own lowering.
                leaves[(numbers[0], numbers[1])] = match[2]

    methods = extractors(decoder)
    tied = ties(read)
    src = read("ARMGenCSMappingInsnOp.inc")
    meta = {
        int(uid): (ins, asm, body)
        for uid, ins, asm, body in re.findall(
            r"/\* ARM_\w+ \((\d+)\) - ARM_INS_(\w+) - ([^\n]*?) \*/(.*?)\n\}\}",
            src,
            re.S,
        )
    }
    maps = read("ARMGenCSMappingInsn.inc")
    implicit = {
        int(i): (r, w)
        for i, r, w in re.findall(
            r"ARM_\w+ /\* (\d+) \*/, ARM_INS_\w+,\s*#ifndef CAPSTONE_DIET\s*\{([^}]+)\}, \{([^}]+)\}",
            maps,
        )
    }
    fields = {}
    programs = {}
    records = []
    specs = {}
    simple = {
        "DPR",
        "QPR",
        "SPR",
        "GPR",
        "Immediate",
        "MQPR",
        "GPRnopc",
        "rGPR",
        "tGPR",
        "ShiftRight8Imm",
        "ShiftRight16Imm",
        "ShiftRight32Imm",
        "ShiftRight64Imm",
    }
    for (uid, method), opname in sorted(leaves.items()):
        # Whole-word modified-immediate lowering expands the encoded element
        # and handles aliases with vector VCVT leaves in simd_immediate.rs.
        if re.fullmatch(r"MVE_(?:VMOV|VMVN|VORR|VBIC)imm[if]\d+", opname):
            continue
        if uid not in meta or method not in methods:
            continue
        ins, asm, body = meta[uid]
        if ins.startswith(("VTBL", "VTBX")):
            continue  # implicit list braces
        asm = asm.replace("${p}", "").replace("${vp}", "")
        parts = asm.split("\t", 1)
        if len(parts) != 2 or not re.fullmatch(r"[a-z][a-z0-9.]+", parts[0]):
            continue
        spelling, args = parts
        raw = methods[method]
        if not raw or any(
            k not in simple | {"PredicateOperand", "VpredROperand"} for k, _ in raw
        ):
            continue
        schema = re.findall(
            r"\{ (CS_OP_\w+), CS_AC_(\w+),[^\n]+?\},?\s*/\* (\w+)", body
        )
        if not schema:
            continue
        slots = {}
        guards = []
        for j, (kind, expr) in enumerate(raw):
            if kind in ("PredicateOperand", "VpredROperand"):
                continue
            if not expr or j >= len(schema):
                break
            fld = fields.setdefault(expr, len(fields))
            slots[schema[j][2]] = (kind, fld, schema[j][1], j)
            guards.append((kind, fld))
        else:
            emitted = []
            for arg in args.split(", "):
                if arg == "#0":
                    emitted.append(("Zero", 0, 1, 255))
                    continue
                sym = re.fullmatch(r"\$(\w+)(?:\$(lane))?", arg)
                if not sym or sym[1] not in slots:
                    break
                kind, f, acc, j = slots[sym[1]]
                a = {"READ": 1, "WRITE": 2, "READ_WRITE": 3}.get(acc)
                if a is None:
                    break
                if j in tied.get(uid, {}).values():
                    a = 3
                lane = 255
                if sym[2]:
                    if "lane" not in slots or slots["lane"][0] != "Immediate":
                        break
                    lane = slots["lane"][1]
                emitted.append((kind, f, a, lane))
            else:
                # Any hidden registers must be copies of an explicit register.
                if any(
                    (k, f) not in [(o, g) for o, g, _, _ in emitted]
                    for k, f in guards
                    if k != "Immediate"
                ):
                    continue
                r, w = implicit[uid]
                regs = lambda v: tuple(re.findall(r"ARM_REG_(\w+)", v))
                spec = (
                    ins,
                    spelling,
                    tuple(emitted),
                    regs(r),
                    regs(w),
                    bool(tied.get(uid)),
                )
                records.append((uid, method, specs.setdefault(spec, len(specs))))
    lines = [
        "// Generated by tools/gen_arm_simd.py from pinned Capstone. See NOTICE.",
        "use super::*;",
        "#[rustfmt::skip]",
        "pub(super) static ROWS: &[(u16,u16,u16)] = &[",
    ]
    lines.extend(f"    ({u},{m},{s})," for u, m, s in records)
    lines += ["];", "#[rustfmt::skip]", "pub(super) static SPECS: &[Spec] = &["]
    reg = lambda names: "&[" + ",".join("R::" + r for r in names) + "]"
    for ins, mnem, args, r, w, wb in specs:
        names = {
            "MQPR": "MveQ",
            "rGPR": "Gpr",
            "tGPR": "Gpr",
            "GPRnopc": "Gpr",
            **{f"ShiftRight{n}Imm": f"Right({n})" for n in (8, 16, 32, 64)},
            "DPR": "DReg",
            "QPR": "QReg",
            "GPR": "Gpr",
            "SPR": "SReg",
            "Immediate": "Immediate",
            "Zero": "Zero",
        }
        ops = ",".join(
            f"(Kind::{names[k]},{f},Access({a}),{lane})" for k, f, a, lane in args
        )
        lines.append(
            f"    Spec {{id:Id::{ins}, mnemonic:{json.dumps(mnem)}, ops:&[{ops}], read:{reg(r)}, written:{reg(w)}, writeback:{str(wb).lower()} }},"
        )
    lines += [
        "];",
        "#[rustfmt::skip]",
        "pub(super) fn field(word:u32, field:u8)->u32 {",
        "    match field {",
    ]
    for e, n in fields.items():
        pieces = []
        for a, b, c in e:
            expr = f"(word >> {a})" if a else "word"
            expr = f"{expr} & {2**b-1}"
            pieces.append(
                f"(({expr}) << {c})" if c else f"({expr})" if len(e) > 1 else expr
            )
        expr = " | ".join(pieces)
        lines.append(f"        {n} => {expr},")
    lines += ['        _ => unreachable!("generated operand field"),', "    }", "}"]
    lines.extend(vfp_qpr_guards(methods, vfp_recipes))
    lines.extend(mve_register_guards(methods, mve_recipes, decoder))
    (OUT / "tables.rs").write_text("\n".join(lines) + "\n")
    print(f"{len(records)} SIMD opcode/recipe pairs, {len(specs)} distinct records")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    main(parser.parse_args().checkout)
