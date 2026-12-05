#!/usr/bin/env python3
"""Extract native AArch32 SIMD, DSP and status-register recipes from pinned Capstone."""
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
    "ARM32",
    "NEONData32",
    "NEONDup32",
    "v8NEON32",
    "v8Crypto32",
    "VFP32",
    "VFPV832",
    "MVE32",
    "Thumb232",
    "Thumb32",
    "Thumb16",
    "Thumb216",
    "ThumbSBit16",
    "NEONLoadStore32",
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
        # Whole-instruction conversions use the same extracted D/Q registers
        # and six-bit fractional scale as the handwritten upstream decoders.
        if "DecodeVSHLMaxInstruction(MI, insn" in body:
            methods[int(name)] = [
                ("QPR", ((12, 4, 0), (22, 1, 4))),
                ("DPR", ((0, 4, 0), (5, 1, 4))),
                ("ElementWidth", ((18, 2, 0),)),
            ]
            continue
        helper = re.search(r"Decode(QADD|SMLA)Instruction\(MI, insn", body)
        if helper:
            fields = (12, 0, 16) if helper[1] == "QADD" else (16, 0, 8, 12)
            methods[int(name)] = [("GPRnopc", ((bit, 4, 0),)) for bit in fields]
            methods[int(name)].append(("PredicateOperand", ((28, 4, 0),)))
            continue
        conversion = re.search(r"Decode(VCVT[QD]|MVEVCVTt1fp)\(MI, insn", body)
        if conversion:
            mve = conversion[1] == "MVEVCVTt1fp"
            cls = "MQPR" if mve else "QPR" if conversion[1] == "VCVTQ" else "DPR"
            methods[int(name)] = [
                (cls, ((13, 3, 0), (22, 1, 3)) if mve else ((12, 4, 0), (22, 1, 4))),
                (cls, ((1, 3, 0), (5, 1, 3)) if mve else ((0, 4, 0), (5, 1, 4))),
                ("ScaleMve" if mve else "ScaleNeon", ((16, 6, 0),)),
            ]
            continue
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


def simd_reg_guards(methods, recipes, decoder):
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
    # These whole-word helpers first try the modified-immediate VMOV family,
    # then require imm6 >= 32 and (for Q) even source/destination D registers.
    section = decoder.split("#define DecodeToMCInst(", 1)[1].split(
        "#define DecodeInstruction(", 1
    )[0]
    converts = {}
    for ordinal, body in re.findall(r"case (\d+): (.*?)return S;", section, re.S):
        match = re.search(r"DecodeVCVT([DQ])\(MI, insn,", body)
        if match:
            converts[int(ordinal)] = match[1] == "Q"
    lines = [
        f"pub(super) fn is_conversion(r:usize)->bool {{ matches!(r,{recipe_pattern(sorted(converts))}) }}",
        "pub(super) fn valid_simd_operands(recipe: usize, word: u32) -> bool {",
        "    let forbidden = match recipe {",
    ]
    for ordinal, q in sorted(converts.items()):
        lines.append(
            f"        {ordinal} => return conversion_operands(word, {str(q).lower()}),"
        )
    for mask, numbers in groups.items():
        lines.append(f"        {recipe_pattern(numbers)} => 0x{mask:08x},")
    return lines + ["        _ => 0,", "    };", "    word & forbidden == 0", "}"]


def mve_register_guards(methods, recipes, decoder, names):
    """MVE vector registers are Q0..Q7 and odd GPR pairs end at R11."""
    # Some decoders take the whole instruction rather than pre-extracted fields.
    # Their register and FP condition restrictions come from ARMDisassembler.c.
    lowered = dict(methods)
    section = decoder.split("#define DecodeToMCInst(", 1)[1].split(
        "#define DecodeInstruction(", 1
    )[0]
    for ordinal, body in re.findall(r"case (\d+): (.*?)return S;", section, re.S):
        recipe = int(ordinal)
        if "DecodeMVEOverlappingLongShift(" in body:
            lowered[recipe] = [("LongPair", ())]
        if "DecodeMVEVADCInstruction(" in body:
            lowered[recipe] = [("MQPR", ((bit, 1, 3),)) for bit in (22, 7, 5)]
        if "DecodeMVEVMOVQtoDReg(" in body or "DecodeMVEVMOVDRegtoQ(" in body:
            lowered[recipe] = [("MQPR", ((22, 1, 3),))]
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
    small_fixed = sorted(
        k
        for k, name in names.items()
        if name.endswith("_fix") and name.startswith("MVE_VCVT") and "16" in name
    )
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
            elif helper == "LongPair":
                tests.add("((word >> 9) & 7) != 6")
            elif helper == "ScaleMve":
                tests.add(
                    f"((word >> 16) & 63) >= if matches!(uid,{recipe_pattern(small_fixed)}) {{48}} else {{32}}"
                )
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
        "pub(super) fn valid_mve_regs(uid:u16,recipe: usize, word: u32) -> bool {",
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


def mve_layouts(meta, names, loops, status):
    """Emit assembly identity and addressing-mode selectors for the MVE leaves."""
    rows = []
    for uid, op in sorted({**names, **loops}.items()):
        if uid not in meta:
            continue
        ins, asm, _ = meta[uid]
        mnemonic = re.sub(r"\$\{[^}]+\}", "", asm.split("\t")[0])
        if uid in loops:
            kind = "LoopUpdate" if op == "t2LEUpdate" else "Loop"
        elif op in ("MVE_ASRLr", "MVE_LSLLr", "MVE_SQRSHRL", "MVE_UQRSHLL"):
            kind = "LongShift"
        elif ins in ("VADC", "VADCI", "VSBC", "VSBCI"):
            kind = "Carry"
        elif ins == "VPNOT":
            kind = "PredicateNot"
        elif op in ("MVE_VMOV_q_rr", "MVE_VMOV_rr_q"):
            kind = "PairToVector" if op.endswith("q_rr") else "PairToScalar"
        elif ins == "VCTP":
            kind = "CountPredicate"
        elif ins in ("VPT", "VPST", "VCMP"):
            kind = "PredScalar" if op.endswith("r") else "PredVector"
        elif re.fullmatch(r"V(?:LD|ST)[24][0-3]", ins):
            kind = "Interleave"
        elif re.fullmatch(r"V(?:LD|ST)R[BDHW]", ins):
            if "_rq" in op:
                kind = "Gather"
            elif "_qi" in op:
                kind = "VectorImmediate"
            elif re.match(r"MVE_V(?:LD|ST)R(?:B[SU]?(?:16|32)|H[SU]?32)", op):
                kind = "LowImmediate"
            else:
                kind = "Immediate"
        else:
            continue
        rows.append(f'    ({uid}, Id::{ins}, "{mnemonic}", Family::{kind}),')
    preds = [uid for uid in names if uid in meta and "${vp}" in meta[uid][1]]
    lines = (
        [
            "// Generated by tools/gen_arm_simd.py using the pinned Capstone tables. See NOTICE.",
            "#[rustfmt::skip]",
            "const EXTRA: &[(u16,Id,&str,Family)] = &[",
        ]
        + rows
        + ["];"]
    )
    lines += [
        "#[rustfmt::skip]",
        "pub(super) fn predicable(op:u16)->bool {",
        "    matches!(op," + recipe_pattern(sorted(preds)) + ")",
        "}",
    ]
    scalar_preds = [uid for uid in names if uid in meta and "${p}" in meta[uid][1]]
    lines.extend(
        [
            "#[rustfmt::skip]",
            "pub(super) fn scalar_predicable(op:u16)->bool {",
            "    matches!(op," + recipe_pattern(sorted(scalar_preds)) + ")",
            "}",
        ]
    )
    lines.extend(["#[rustfmt::skip]", "const STATUS_MEMORY: &[(u16,R)] = &["])
    lines.extend(f"    ({uid},R::{reg})," for uid, reg in sorted(status.items()))
    lines.append("];")
    (OUT / "mve_extra.rs").write_text("\n".join(lines) + "\n")


def main(checkout):
    def read(name):
        return subprocess.check_output(
            ["git", "-C", checkout, "show", f"{PIN}:arch/ARM/{name}"], text=True
        )

    OUT.mkdir(parents=True, exist_ok=True)
    registers = read("ARMGenSystemRegister.inc")
    banked = re.findall(
        r'\{ "(\w+)", \{ \.raw_val = ARM_BANKEDREG_\w+ \}, (0x[0-9A-Fa-f]+) \}',
        registers,
    )
    sys_rows = re.findall(
        r'\{ "(\w+)", \{ \.raw_val = ARM_MCLASSSYSREG_\w+ \}, 0x[0-9A-Fa-f]+, (0x[0-9A-Fa-f]+), (0x[0-9A-Fa-f]+),',
        registers,
    )
    assert len(sys_rows) == 53
    sysids = dict(
        re.findall(
            r"ARM_(t2MRS_M|t2MSR_M|(?:t2)?MRSbanked|(?:t2)?MSRbanked)\s*=\s*(\d+)",
            read("ARMGenInstrInfo.inc"),
        )
    )
    generated = [
        "// Generated by tools/gen_arm_simd.py from pinned Capstone. See NOTICE."
    ]
    generated.extend(
        f"const {name.upper()}:u16 = {uid};" for name, uid in sorted(sysids.items())
    )
    generated.append("const BANKED:&[(u16,&str)] = &[")
    generated.extend(
        f'    ({n},"{name}"),'
        for name, n in sorted(banked, key=lambda p: int(p[1], 16))
    )
    generated.extend(["];", "const SYSREGS:&[(u16,u16,&str)] = &["])
    for name, key, encoding in sorted(sys_rows, key=lambda row: int(row[1], 16)):
        generated.append(f'    ({key}, {encoding}, "{name}"),')
    (OUT / "mclass_registers.rs").write_text("\n".join(generated + ["];"]) + "\n")
    decoder = read("ARMGenDisassemblerTables.inc")
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "features.bin").write_bytes(feature_masks(decoder, read))
    leaves = {}
    mve_names = {}
    loop_names = {}
    media_special = {}
    status_memory = {}
    simd_recipes = set()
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
            if table == "VFP32":
                status = re.fullmatch(
                    r"V(?:LD|ST)R_(P0|VPR|FPCXTNS|FPCXTS|FPSCR|FPSCR_NZCVQC)_(?:off|pre|post)",
                    match[2],
                )
                if status:
                    status_memory[numbers[0]] = status[1]
            if table == "MVE32":
                mve_recipes.add(numbers[1])
                mve_names[numbers[0]] = match[2]
            if table in (
                "VFP32",
                "VFPV832",
                "NEONData32",
                "v8NEON32",
                "NEONDup32",
                "v8Crypto32",
            ):
                simd_recipes.add(numbers[1])
            if table == "Thumb232" and (
                match[2] in ("t2LE", "t2LEUpdate", "t2WLS", "t2DLS")
                or match[2].startswith(
                    ("MVE_LETP", "MVE_LCTP", "MVE_DLSTP", "MVE_WLSTP")
                )
            ):
                loop_names[numbers[0]] = match[2]
            if table in ("ARM32", "Thumb232"):
                stem = match[2].removeprefix("t2")
                if stem in ("PKHBT", "PKHTB", "SSAT", "USAT", "SSAT16", "USAT16"):
                    media_special[numbers[0]] = stem
                if re.fullmatch(
                    r"(?:[SU](?:H|Q)?|Q)(?:ADD(?:8|16)|SUB(?:8|16)|ASX|SAX)|Q(?:D)?(?:ADD|SUB)|SEL|CRC32C?[BHW]|SM(?:LA|UL|U|LS|ML|MU)[A-Z]*|UMAAL|USAD8|USADA8",
                    stem,
                ):
                    leaves[(numbers[0], numbers[1])] = match[2]
            if table not in (
                "ARM32",
                "VFP32",
                "Thumb232",
                "Thumb32",
                "Thumb16",
                "Thumb216",
                "ThumbSBit16",
                "NEONLoadStore32",
            ):  # Scalar VFP has its own lowering.
                leaves[(numbers[0], numbers[1])] = match[2]

    scalar_lines = [
        "// Generated by tools/gen_arm_simd.py from pinned Capstone. See NOTICE.",
        "const SPECIAL:&[(u16,Id)]=&[",
    ]
    scalar_lines.extend(f"    ({k},Id::{v})," for k, v in sorted(media_special.items()))
    (OUT / "media_special.rs").write_text("\n".join(scalar_lines + ["];"]) + "\n")
    # These reduction aliases have the same operands as the canonical instruction.
    writer = read("ARMGenAsmWriter.inc")
    alias_strings = dict(
        re.findall(
            r'/\* (\d+) \*/ "(v\w+)\$',
            writer.split("static const char AsmStrings[] =", 1)[1],
        )
    )
    reduction_aliases = {
        op: alias_strings[offset]
        for op, offset in re.findall(
            r"// ARM_(MVE_(?:VMLADAV|VMLALDAV|VRMLALDAVH)\w+) - \d+\s+\{(\d+),", writer
        )
        if offset in alias_strings
    }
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
    # Thumb exception-return and immediate-throw aliases share public IDs
    # with other allocation tables, so retain their exact instruction UIDs.
    info = read("ARMGenInstrInfo.inc")
    internal_ids = {
        int(re.search(rf"ARM_{name}\s*=\s*(\d+)", info)[1])
        for name in ("t2SUBS_PC_LR", "t2UDF", "t2RRX")
    }
    scalar_src = [
        "// Generated by tools/gen_arm_simd.py from pinned Capstone. See NOTICE.",
        "const SCALAR:&[(u16,Id)] = &[",
    ]
    for uid, (ins, _, _) in sorted(meta.items()):
        if uid in internal_ids or re.fullmatch(
            r"(?:LDA(?:EX)?|LDREX|STL(?:EX)?|STREX)[BHD]?|SWPB?|SMC|HVC|CSEL|CSINC|CSINV|CSNEG",
            ins,
        ):
            scalar_src.append(f"    ({uid},Id::{ins}),")
    (OUT / "scalar_extensions.rs").write_text("\n".join(scalar_src + ["];"]) + "\n")
    recoverable = re.compile(
        r"MUL|TST|TEQ|CMP|CMN|MOV|MVN|AND|BIC|ORR|ORN|EOR|ADC|SBC|RSB|ADD|SUB|MRS|[SU]XTA?(?:B|B16|H)|LDR(?:D|H|HT|SB|SBT|SH|SHT)|STR(?:D|H|HT)|BFC|BFI|SBFX|UBFX"
    )
    recover = [
        "// Generated by tools/gen_arm_simd.py from pinned Capstone. See NOTICE.",
        "const RECOVERABLE: &[(u16,Id)] = &[",
    ]
    for uid, (ins, _, _) in sorted(meta.items()):
        if recoverable.fullmatch(ins):
            recover.append(f"    ({uid},Id::{ins}),")
    (OUT / "softfail.rs").write_text("\n".join(recover + ["];"]) + "\n")
    # These predicates belong to the operand programs, after opcode selection.
    # Predicated A32 instructions reject condition 15. The whole-instruction
    # helpers below explicitly reinterpret it for CPS, SETPAN, RFE or SRS.
    case_bodies = dict(
        (int(n), b)
        for n, b in re.findall(
            r"case (\d+): (.*?)return S;",
            decoder.split("#define DecodeToMCInst(", 1)[1].split(
                "#define DecodeInstruction(", 1
            )[0],
            re.S,
        )
    )
    guards = {}
    for n, body in case_bodies.items():
        args = methods.get(n, [])

        def has_arg(name, shift):
            return (name, ((shift, 4, 0),)) in args

        guards[n] = set()
        if has_arg("PredicateOperand", 28) or re.search(
            r"Decode(?:AddrMode[23](?:Idx)?Instruction|DoubleReg(?:Store|Load)|LDR|ArmMOVTWInstruction|HINTInstruction|(?:STR|LDR)Pre(?:Imm|Reg))\(MI, insn",
            body,
        ):
            guards[n].add("w >> 28 != 15")
        if has_arg("Coprocessor", 8) or "DecoderForMRRC2AndMCRR2(MI, insn" in body:
            guards[n].add("w >> 8 & 14 != 10")
        if re.search(r"Decode(?:QADDInstruction|SMLAInstruction|Swap)\(MI, insn", body):
            guards[n].discard("w >> 28 != 15")
            guards[n].add("w >> 28 != 15 || cps")
        if "DecodeTSTInstruction(MI, insn" in body:
            guards[n].add("w >> 28 != 15 || (c.v8 && w & 0xfff0_00f0 == 0xf110_0000)")
        if "DecodeCPSInstruction(MI, insn" in body:
            guards[n].add("cps")
        if "DecodeMemMultipleWritebackInstruction(MI, insn" in body:
            guards[n].add("w >> 28 != 15 || w & 0x0050_0000 == 0x0010_0000")
        if "DecodeT2Adr(MI, insn" in body:
            guards[n].add("(w >> 21 ^ w >> 23) & 1 == 0")
        if ("MSRMask", ((16, 4, 0), (22, 1, 4))) in args:
            guards[n].add("c.mclass || w & 0x004f_0000 != 0")
        if "DecodeThumb2BCCInstruction(MI, insn" in body:
            guards[n].add(
                "w >> 22 & 15 < 14 || matches!(w >> 4, 0xf3bf8f4..=0xf3bf8f6)"
            )
    outputs = [
        "// Generated by tools/gen_arm_simd.py from pinned Capstone. See NOTICE.",
        "pub(super) fn scalar_operands(c:Ctx, w:u32, recipe:usize) -> bool {",
        "    let cps = w & 0x0ff1_0020 == 0x0100_0000 && w >> 18 & 3 != 1;",
        "    match recipe {",
    ]
    grouped = {}
    for n, conditions in sorted(guards.items()):
        if conditions:
            grouped.setdefault(tuple(sorted(conditions)), []).append(n)
    for checks, ns in grouped.items():
        expr = " && ".join(
            f"({check})" if len(checks) > 1 else check for check in checks
        )
        outputs.append(f"        {recipe_pattern(ns)} => {expr},")
    cps_recipes = sorted(
        n
        for n, b in case_bodies.items()
        if re.search(
            r"Decode(?:CPSInstruction|QADDInstruction|SMLAInstruction|Swap)\(MI, insn",
            b,
        )
    )
    outputs.extend(
        [
            "        _ => true,",
            "    }",
            "}",
            "fn cps_recipe(recipe:usize) -> bool {",
            f"    matches!(recipe, {recipe_pattern(cps_recipes)})",
            "}",
        ]
    )
    (OUT / "allocation.rs").write_text("\n".join(outputs) + "\n")
    list_src = [
        "// Generated by tools/gen_arm_simd.py from pinned Capstone. See NOTICE.",
        "const LISTS:&[(u16,Id)] = &[",
    ]
    for uid, (ins, _, _) in sorted(meta.items()):
        if ins in (
            "VLDMIA",
            "VLDMDB",
            "VSTMIA",
            "VSTMDB",
            "FLDMIAX",
            "FLDMDBX",
            "FSTMIAX",
            "FSTMDBX",
            "VSCCLRM",
            "VSHLL",
            "LDM",
            "STM",
            "LDMDB",
            "STMDB",
            "CLRM",
            "VTBL",
            "VTBX",
        ):
            list_src.append(f"    ({uid},Id::{ins}),")
    (OUT / "register_lists.rs").write_text("\n".join(list_src + ["];"]) + "\n")
    mve_layouts(meta, mve_names, loop_names, status_memory)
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
        "DPR_8",
        "DPR_VFP2",
        "SPR_8",
        "HPR",
        "LongShiftOperand",
        "QPR",
        "SPR",
        "GPR",
        "Immediate",
        "MQPR",
        "GPRnopc",
        "rGPR",
        "tGPR",
        "tGPREven",
        "tGPROdd",
        "ScaleMve",
        "ScaleNeon",
        "PowerTwoOperand_0_3",
        "ElementWidth",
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
        if opname in reduction_aliases:
            spelling = reduction_aliases[opname] + "." + spelling.split(".", 1)[1]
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
            if kind in ("DPR_8", "DPR_VFP2", "SPR_8"):
                # Lane encodings restrict the D register to D0-D7 or D0-D15.
                # Validate that the extracted fields already prove the bound.
                maximum = sum(((1 << width) - 1) << shift for _, width, shift in expr)
                if maximum >= (8 if kind == "DPR_8" else 16):
                    break
                kind = "SPR" if kind == "SPR_8" else "DPR"
            fld = fields.setdefault(expr, len(fields))
            slots[schema[j][2]] = (kind, fld, schema[j][1], j)
            guards.append((kind, fld))
        else:
            emitted = []
            for arg in args.split(", "):
                if arg in ("#0", "#8", "#16", "#32"):
                    emitted.append(("Literal" + arg[1:], 0, 1, 255))
                    continue
                sym = re.fullmatch(r"\$(\w+)(?:\$(lane|Idx|idx))?", arg)
                if not sym or sym[1] not in slots:
                    break
                kind, f, acc, j = slots[sym[1]]
                a = {"READ": 1, "WRITE": 2, "READ_WRITE": 3}.get(acc)
                if a is None:
                    break
                # Writers may name either side of a tied operand. The public
                # register carries the combined read and write access.
                ties_for_instruction = tied.get(uid, {})
                if j in ties_for_instruction or j in ties_for_instruction.values():
                    a = 3
                lane = 255
                if sym[2]:
                    if sym[2] not in slots or slots[sym[2]][0] != "Immediate":
                        break
                    lane = slots[sym[2]][1]
                if (
                    sym[1] == "rot"
                    and kind == "Immediate"
                    and ins in ("VCADD", "VHCADD", "VCMLA", "VCMUL")
                ):
                    kind = "RotationOdd" if ins in ("VCADD", "VHCADD") else "Rotation"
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
            "HPR": "SReg",
            "Immediate": "Immediate",
            **{"Literal" + str(n): f"Literal({n})" for n in (0, 8, 16, 32)},
            "RotationOdd": "Rotation(180,90)",
            "Rotation": "Rotation(90,0)",
            "tGPREven": "Gpr",
            "tGPROdd": "OddGpr",
            "ScaleMve": "ScaleMve",
            "ScaleNeon": "ScaleNeon",
            "PowerTwoOperand_0_3": "PowerTwo",
            "ElementWidth": "ElementWidth",
            "LongShiftOperand": "LongShift",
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
        if len(e) == 1 and e[0][2] != 0:
            expr = expr[1:-1]
        lines.append(f"        {n} => {expr},")
    lines += ['        _ => unreachable!("generated operand field"),', "    }", "}"]
    lines.append("use super::conversion_operands;")
    lines.extend(simd_reg_guards(methods, simd_recipes, decoder))
    lines.extend(mve_register_guards(methods, mve_recipes, decoder, mve_names))
    (OUT / "tables.rs").write_text("\n".join(lines) + "\n")
    print(f"{len(records)} SIMD/DSP opcode/recipe pairs, {len(specs)} distinct records")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    main(parser.parse_args().checkout)
