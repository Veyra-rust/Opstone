#!/usr/bin/env python3
"""Extract instruction metadata, operand recipes and Intel and AT&T operand orders from the pinned tables.

The generated writers are evaluated symbolically at generation time by a host C compiler.
Operand references, EVEX detail callbacks and constant strings are retained.
The shipped crate interprets these compact records in safe Rust.
"""
import argparse
import re
import struct
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PIN = "3fac3cfada378a610c23c39cc027df449c27f5be"


def templates(source, count):
    source = source.replace(
        "SStream_concat0(O, AsmStrs+",
        "if (!(Bits & 16383)) return; SStream_concat0(O, AsmStrs+",
    )
    printers = sorted(set(re.findall(r"\b(print\w+)\(MI,", source)))
    funcs = [
        "#include <stdio.h>",
        "#include <stdint.h>",
        "typedef unsigned MCInst, SStream;",
        "#define MCInst_getOpcode(mi) (*(mi))",
        "#define SStream_concat0(s,p) fputs(p,stdout)",
    ]
    funcs.extend(
        f'#define {name}(mi,n,s) printf("@{name[5:]}(%d)@",n)' for name in printers
    )
    detail = {
        "op_addAvxBroadcast": '#define op_addAvxBroadcast(mi,n) printf("@Broadcast(%d)@",n)',
        "op_addAvxZeroOpmask": '#define op_addAvxZeroOpmask(mi) fputs("@ZeroMask(0)@",stdout)',
        "op_addAvxSae": '#define op_addAvxSae(mi) fputs("@Sae(0)@",stdout)',
    }
    for name in sorted(set(re.findall(r"\b(op_add\w+)\(MI", source))):
        funcs.append(detail.get(name, f"#define {name}(...)"))
    for elements in sorted(set(re.findall(r"X86_AVX_BCAST_(\d+)", source)), key=int):
        funcs.append(f"#define X86_AVX_BCAST_{elements} {elements}")
    with tempfile.TemporaryDirectory() as tmp:
        src, exe = Path(tmp) / "gen.c", Path(tmp) / "gen"
        src.write_text(
            "\n".join(funcs)
            + "\n"
            + source
            + f"\nint main(void){{for(unsigned i=0;i<{count};i++){{printInstruction(&i,NULL);putchar(10);}}}}"
        )
        subprocess.run(["cc", "-std=c99", str(src), "-o", str(exe)], check=True)
        out = subprocess.check_output([str(exe)]).decode().splitlines()
        assert len(out) == count, len(out)
        return out


def generate(ref):
    def git_blob(path):
        return subprocess.check_output(
            ["git", "-C", ref, "show", f"{PIN}:{path}"], text=True
        )

    def read(name):
        return git_blob("arch/X86/" + name)

    const = git_blob("bindings/python/capstone/x86_const.py")
    ids = dict((k, int(v)) for k, v in re.findall(r"^X86_(\w+) = (\d+)$", const, re.M))
    uids = {
        int(v): k
        for k, v in re.findall(r"\bX86_(\w+)\s*=\s*(\d+)", read("X86GenInstrInfo.inc"))
    }
    dec = read("X86GenDisassemblerTables.inc")
    specs = [(a, b) for a, b in re.findall(r"\{ ENCODING_(\w+), TYPE_(\w+) \}", dec)]
    recipe = [int(v) for v in re.findall(r"\{ /\* \d+ \*/\s*(\d+),", dec)]
    asm = templates(read("X86GenAsmWriter1.inc"), len(recipe))
    att = templates(read("X86GenAsmWriter.inc"), len(recipe))
    mapping = {}
    for name, pub, r, w, groups, br, ind in re.findall(
        r"\bX86_(\w+), X86_INS_(\w+), \d+,\s*#ifndef CAPSTONE_DIET\s*\{([^}]+)\}, \{([^}]+)\}, \{([^}]+)\}, (\d), (\d)",
        read("X86MappingInsn.inc"),
    ):
        regs = lambda s: tuple(ids[t] for t in re.findall(r"X86_(REG_\w+)", s))
        flow = 0
        if "GRP_IRET" in groups or "GRP_INT," in groups:
            flow = 5
        elif "GRP_RET" in groups:
            flow = 4
        elif "GRP_CALL" in groups:
            flow = 3
        elif pub in ("JMP", "LJMP"):
            flow = 1
        elif int(br) or int(ind) or pub in ("LOOP", "LOOPE", "LOOPNE"):
            flow = 2
        elif pub in (
            "HLT",
            "UD0",
            "UD1",
            "UD2",
            "INT",
            "INT1",
            "INT3",
            "INTO",
            "SYSRET",
            "SYSRETQ",
            "SYSEXIT",
            "SYSEXITQ",
        ):
            flow = 5
        mapping[name] = (ids["INS_" + pub], regs(r), regs(w), flow)
    flag_values = {
        name: 1 << int(bit)
        for name, bit in re.findall(
            r"^X86_((?:EFLAGS|FPU_FLAGS)_\w+) = 1\s*<<\s*(\d+)$", const, re.M
        )
    }
    flag_values.update(ids)
    insn_flags = {}
    detail = {}
    access_by_name = {}
    for name, flag, acs in re.findall(
        r"/\* X86_(\w+), X86_INS_\w+:[^\n]*\*/\s*([^,]+),\s*\{([^}]+)\}",
        read("X86MappingInsnOp.inc"),
    ):
        mask = sum(
            (int("AC_READ" in a) + 2 * int("AC_WRITE" in a)) << (2 * i)
            for i, a in enumerate(acs.split(","))
        )
        insn_flags[name] = sum(
            flag_values[key] for key in set(re.findall(r"X86_(\w+)", flag))
        )
        detail[name] = mask
        access_by_name[name] = [
            int("AC_READ" in a) + 2 * int("AC_WRITE" in a)
            for a in acs.split(",")
            if "CS_AC_" in a
        ]
    widths = {
        k: int(w)
        for w, k in re.findall(
            r"^\{\d+, (\d+), X86_(\w+)\}", read("X86ImmSize.inc"), re.M
        )
    }
    rust = ["// Generated by tools/gen_x86_operands.py from Capstone. See NOTICE."]
    out = {}

    def enum(n, names):
        names = sorted(set(names))
        rust.append(
            "#[allow(non_upper_case_globals,dead_code)]\npub(super) mod " + n + " {"
        )
        rust.extend(f"    pub const {v}: u8 = {i};" for i, v in enumerate(names))
        rust.append("}")
        return {v: i for i, v in enumerate(names)}

    enc = enum("enc", (a for a, b in specs))
    typ = enum("ty", (b for a, b in specs))
    out["recipes.bin"] = bytes(x for a, b in specs for x in (enc[a], typ[b]))
    implicits = {}
    strings = bytearray(b"\0")
    offsets = {"": 0}

    def string(s):
        if s not in offsets:
            offsets[s] = len(strings)
            strings.extend(s.encode() + b"\0")
        return offsets[s]

    layouts = {}
    records = bytearray()
    att_indices = bytearray()
    cls = {v[4:].lower(): num for v, num in ids.items() if v.startswith("REG_")}
    cls["st(0)"] = cls["st0"]
    special = (
        "Operand",
        "PCRelImm",
        "U8Imm",
        "anymem",
        "opaquemem",
        "SSEAVXCC",
        "XOPCC",
        "RoundingControl",
    )
    kinds = enum(
        "printer",
        ["Lit", "Reg", "One", "ImplicitSt0", "ImplicitOne", "TextXmm"]
        + list(special)
        + sorted(set(re.findall(r"@(\w+)\(", "".join(asm)))),
    )
    literal_reg = re.compile(
        r"\bst\(0\)|\b(?:al|ax|eax|rax|cl|dx|ecx|cs|es|fs|ds|ss|gs|xmm0)\b|(?<![a-z0-9])1(?![a-z0-9])"
    )

    def layout(template):
        # Store a literal/token sequence. Fixed operands embedded in the writer
        # become ordinary structured operands just like register placeholders.
        mn, _, tail = template.partition("\t")
        ops = []

        def lit(s):
            pos = 0
            for m in literal_reg.finditer(s):
                if m.start() > pos:
                    ops.append((kinds["Lit"], string(s[pos : m.start()])))
                v = m.group()
                ops.append((kinds["One"], 1) if v == "1" else (kinds["Reg"], cls[v]))
                pos = m.end()
            if pos < len(s):
                ops.append((kinds["Lit"], string(s[pos:])))

        pos = 0
        for m in re.finditer(r"@(\w+)\((\d+)\)@", tail):
            lit(tail[pos : m.start()])
            ops.append((kinds[m[1]], int(m[2])))
            pos = m.end()
        lit(tail[pos:])
        return string(mn), tuple(ops)

    by_name = {name: uid for uid, name in uids.items()}
    # The upstream readOperands implementation corrects the disp8 scaling for
    # this EVEX VMOVQ memory store by using the other VMOVQ store recipe.
    recipe[by_name["VMOVPQIto64Zmr"]] = recipe[by_name["VMOVPQI2QIZmr"]]
    for uid, (r, t) in enumerate(zip(recipe, asm)):
        name = uids.get(uid, "")
        pub, rd, wr, flow = mapping.get(name, (0, (), (), 0))
        key = rd, wr
        imp = implicits.setdefault(key, len(implicits))
        access = detail.get(name, 0)
        if "xmm0" in t:
            # The Intel writer prints xmm0 and omits it from explicit operand detail.
            t = t.replace("xmm0", "@TextXmm(0)@")
        if name == "XCH_F":
            t = t.replace("\t", "\t@ImplicitSt0(0)@")
        if name.startswith("RCL") and name.endswith("m1") and ", 1" not in t:
            t += "@ImplicitOne(0)@"
        lkey = layout(t)
        lay = layouts.setdefault(lkey, len(layouts))
        # AT&T printer slots resolve to the same structured operands. Record
        # the projection once here, including exceptional non-reversed forms.
        ignore = {
            kinds[k]
            for k in (
                "Lit",
                "TextXmm",
                "RoundingControl",
                "Broadcast",
                "ZeroMask",
                "Sae",
            )
        }
        public = {}
        index = 0
        for k, n in lkey[1]:
            if k in ignore:
                continue
            if k == kinds["ImplicitOne"]:
                k, n = kinds["One"], 1
            if k == kinds["ImplicitSt0"]:
                k, n = kinds["Reg"], cls["st0"]
            public[k, n] = index
            index += 1
        a = (
            att[uid]
            .replace("%xmm0", "@TextXmm(0)@")
            .replace("%", "")
            .replace("$1", "1")
        )
        mnemonic, ops = layout(a)
        ops = list(ops)
        if (kinds["One"], 1) not in ops and re.fullmatch(
            r"(?:SHL|SAL|SHR|SAR|RCL|RCR|ROL|ROR)(?:8|16|32|64)[rm]1", name
        ):
            ops.insert(0, (kinds["ImplicitOne"], 0))
        # The reference reverses the mapping's access array independently of
        # writer slot order. With an explicit EVEX opmask it puts destination
        # and mask last if every public operand has a mapping entry.
        accesses = access_by_name.get(name, [])
        opmask = any(specs[r * 6 + idx][0] == "WRITEMASK" for idx in range(6))
        count = sum(k not in ignore for k, _ in ops)
        att_access = accesses[::-1]
        if opmask and len(accesses) >= 2 and len(accesses) == count:
            att_access = accesses[:1:-1] + accesses[:2]
        detail_index = 0
        pattern = []
        for k, n in ops:
            if k not in ignore:
                key = (k, n)
                if k == kinds["ImplicitOne"]:
                    key = (kinds["One"], 1)
                if k == kinds["ImplicitSt0"]:
                    key = (kinds["Reg"], cls["st0"])
                n = public[key]
                if not (
                    k == kinds["Reg"]
                    and (name.startswith("STOS") or name == "FPNCEST0r")
                ):
                    n |= (
                        att_access[detail_index]
                        if detail_index < len(att_access)
                        else 0
                    ) << 8
                    detail_index += 1
            pattern.append((k, n))
        att_id = layouts.setdefault((mnemonic, tuple(pattern)), len(layouts))
        att_indices.extend(struct.pack("<H", att_id))
        records.extend(
            struct.pack("<HHHHHBB", pub, r, lay, imp, access, widths.get(name, 0), flow)
        )
    alternatives = dict(
        re.findall(
            r"case X86_(\w+):\s*NewOpc = X86_(\w+);",
            read("X86Disassembler.c"),
        )
    )
    out["alternate.bin"] = b"".join(
        struct.pack("<H", by_name.get(alternatives.get(uids.get(uid)), 0))
        for uid in range(len(recipe))
    )
    flags = list(
        dict.fromkeys(insn_flags.get(uids.get(uid), 0) for uid in range(len(recipe)))
    )
    assert len(flags) <= 256
    out["flag_masks.bin"] = b"".join(struct.pack("<Q", v) for v in flags)
    out["flag_indices.bin"] = bytes(
        flags.index(insn_flags.get(uids.get(uid), 0)) for uid in range(len(recipe))
    )
    out["records.bin"] = records
    out["att_layouts.bin"] = att_indices
    ldata = bytearray()
    off = bytearray()
    for mn, ops in layouts:
        off.extend(struct.pack("<I", len(ldata)))
        ldata.extend(struct.pack("<IB", mn, len(ops)))
        for k, v in ops:
            ldata.extend(struct.pack("<BH", k, v))
    out.update(
        {"layouts.bin": ldata, "layout_offsets.bin": off, "strings.bin": strings}
    )
    blob = bytearray()
    off = bytearray()
    for rd, wr in implicits:
        off.extend(struct.pack("<H", len(blob)))
        blob.extend(bytes((len(rd), len(wr))))
        for reg in rd + wr:
            blob.extend(struct.pack("<H", reg))
    out.update({"implicit.bin": blob, "implicit_offsets.bin": off})
    source = read("X86Mapping.c")
    for bits in (32, 64):
        sizes = source.split(f"const uint8_t regsize_map_{bits}[] = {{", 1)[1].split(
            "};", 1
        )[0]
        out[f"regwidth{bits}.bin"] = bytes(
            map(int, re.findall(r"^\s*(\d+),", sizes, re.M))
        )
    out["schema.rs"] = ("\n".join(rust) + "\n").encode()
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    rev = subprocess.check_output(
        ["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True
    ).strip()
    if rev != PIN:
        parser.error("unexpected reference revision " + rev)
    for n, b in generate(args.reference).items():
        p = ROOT / "src/x86/data" / n
        if args.check:
            if p.read_bytes() != b:
                raise SystemExit("stale " + str(p))
        else:
            p.write_bytes(b)


if __name__ == "__main__":
    main()
