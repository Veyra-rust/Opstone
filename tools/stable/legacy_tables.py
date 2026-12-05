"""Shared extraction of LLVM 16-bit-jump decoder bytecode, operand programs and writer aliases."""

import ast
import collections
import json
import re
from gen_riscv import arr, clean, validate_bytecode


def enum_values(source, prefix):
    return {
        k: int(v)
        for k, v in re.findall(prefix + r"_(\w+)\s*=\s*(\d+)", source.split("};")[0])
    }


def tables(src, opcode_count, recipe_count, word_bits=32):
    """Widen 16-bit table jumps to the shared interpreter's 24-bit format."""
    operations = [
        "ExtractField",
        "FilterValue",
        "CheckField",
        "CheckPredicate",
        "Decode",
        "TryDecode",
        "SoftFail",
        "Fail",
    ]
    for name, body in re.findall(r"DecoderTable(\w+)\[\] = \{(.*?)\};", src, re.S):
        relocated = {}
        fixups = []
        code = []
        for pos, op, args in re.findall(
            r"/\*\s*(\d+)\s*\*/\s*MCD_OPC_(\w+),([^/\n]*)", body
        ):
            pos = int(pos)
            relocated[pos] = len(code)
            values = [int(x) for s in args.split(",") if (x := s.strip())]
            if op in ("FilterValue", "CheckField", "CheckPredicate"):
                target = (
                    pos + len(values) + 1 + int.from_bytes(bytes(values[-2:]), "little")
                )
                fixups.append((len(code) + len(values) - 1, target))
                values[-2:] = [0, 0, 0]
            code.extend([operations.index(op) + 1, *values])
        for pos, target in fixups:
            code[pos : pos + 3] = (relocated[target] - (pos + 3)).to_bytes(3, "little")
        code.append(0)
        validate_bytecode(code, opcode_count, recipe_count, word_bits)
        yield name, bytes(code)


def recipes(source, count):
    body = (
        source.split("#define DecodeToMCInst")[1]
        .split("#define DecodeInstruction")[0]
        .replace("\\", "")
    )
    rows = []
    names = set()
    for idx, text in re.findall(r"case (\d+):(.*?)return S;", body, re.S):
        assert int(idx) == len(rows)
        fields = []
        steps = []
        for s in map(str.strip, text.splitlines()):
            if not s:
                continue
            if s == "tmp = 0;":
                fields = []
                continue
            m = re.fullmatch(
                r"tmp (=|\|=) fieldname\(insn, (\d+), (\d+)\)(?: << (\d+))?;", s
            )
            if m:
                if m[1] == "=":
                    fields = []
                fields.append(f"({m[2]},{m[3]},{m[4] or 0})")
                continue
            if s == "MCOperand_CreateImm0(MI, tmp);":
                name = "Imm"
            else:
                m = re.fullmatch(
                    r"if \(Decode(\w+)\(MI, (insn|tmp), Address, Decoder\) == MCDisassembler_Fail\) return MCDisassembler_Fail;",
                    s,
                )
                if not m:
                    raise ValueError(s)
                name = m[1].replace("_", "")
                if m[2] == "insn":
                    fields = []
            names.add(name)
            steps.append(f"(Helper::{name},{arr(fields)})")
            fields = []
        rows.append(arr(steps))
    assert len(rows) == count
    return rows, sorted(names)


def generated_aliases(asm, reg, classes, prefix, custom=(), raw=False):
    out = collections.defaultdict(list)
    src = clean(
        asm.split("switch (MCInst_getOpcode(MI)) {")[1].split("tmp = cs_strdup")[0]
    )
    for name, body in re.findall(
        rf"case {prefix}_(\w+):(.*?)(?=case {prefix}_|\Z)", src, re.S
    ):
        for test, template in re.findall(
            r'if \((.*?)\) \{\s*AsmString = ("[^"]+");', body, re.S
        ):
            cond = []
            for c in test.split(" &&"):
                c = re.sub(r"MCInst_getOperand\(MI, (\d+)\)", r"O\1", c.strip())
                if m := re.fullmatch(r"MCInst_getNumOperands\(MI\) == (\d+)", c):
                    v = f"Count({m[1]})"
                elif m := re.fullmatch(r"MCOperand_is(Reg|Imm)\(O(\d+)\)", c):
                    v = f"Is{m[1]}({m[2]})"
                elif m := re.fullmatch(
                    rf"GETREGCLASS_CONTAIN\({prefix}_(\w+)RegClassID, (\d+)\)", c
                ):
                    v = f"Class({m[2]},{arr(classes[m[1]])})"
                elif m := re.fullmatch(
                    rf"MCOperand_getReg\(O(\d+)\) == {prefix}_(\w+)", c
                ):
                    v = f"Reg({m[1]},{reg[m[2]]})"
                elif m := re.fullmatch(
                    r"MCOperand_getReg\(O(\d+)\) == MCOperand_getReg\(O(\d+)\)", c
                ):
                    v = f"SameReg({m[1]},{m[2]})"
                elif m := re.fullmatch(r"MCOperand_getImm\(O(\d+)\) == (-?\d+)", c):
                    v = f"Imm({m[1]},{m[2]})"
                else:
                    raise ValueError(c)
                cond.append("Cond::" + v)
            encoded = ast.literal_eval(template)
            template = re.sub(
                r"\$\xff(.)(.)",
                lambda m: f"@{custom[ord(m[2])-1]}_{ord(m[1])-1}@",
                encoded,
            )
            text = re.sub(
                r"\$(.)",
                lambda m: f"@Operand_{ord(m[1])-1}@",
                template,
            )
            out[name].append((cond, text, encoded.encode("latin-1")) if raw else (cond, text))
    assert sum(map(len, out.values())) == src.count('AsmString = "')
    return out


def public_names(constants, names, prefix, header):
    ids = [header, "use super::{Group, InstructionId, Register};"]
    ffi = [header, "use std::ffi::CStr;"]
    for kind, ty in [("REG", "Register"), ("INS", "InstructionId"), ("GRP", "Group")]:
        ids.append(f"impl {ty} {{")
        for name, val in constants.items():
            if k := re.fullmatch(prefix + "_" + kind + "_(\\w+)", name):
                name = k[1]
                name = "R" + name if name[0].isdigit() else name
                ids.append(f"    pub const {name}: Self = Self({val});")
        ids.append("}")
        store = names[kind]
        ids.append(f"pub(super) static {kind}: &[&str] = &[")
        ffi.append(f"pub(super) static {kind}: &[Option<&CStr>] = &[")
        for i in range(max(store) + 1):
            ids.append("    " + json.dumps(store.get(i, "")) + ",")
            ffi.append(
                "    "
                + ("Some(c" + json.dumps(store[i]) + ")" if i in store else "None")
                + ","
            )
        ids.append("];")
        ffi.append("];")
    return "\n".join(ids) + "\n", "\n".join(ffi) + "\n"
