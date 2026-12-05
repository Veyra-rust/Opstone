"""Extract stable metadata that all encodings of a public ID share in a mode."""
import collections
from pathlib import Path
import re
import os
import subprocess
import tempfile


def generate(upstream, dest):
    constants=set();records=[]
    for arch,directory in [("ARM","ARM"),("ARM64","AArch64"),("X86","X86")]:
        mapping=(upstream/"arch"/directory/(directory+"MappingInsn.inc")).read_text()
        pattern=r"\{\s*(\w+),\s*("+arch+r"_INS_\w+),\s*(?:\d+,\s*)?#ifndef CAPSTONE_DIET\s*\{([^}]+)\},\s*\{([^}]+)\},\s*\{([^}]+)\},\s*(\d+),\s*(\d+)"
        entries=re.findall(pattern,mapping)
        assert len(entries)>200
        for opcode,insn,r,w,g,branch,indirect in entries:
            variant="THUMB" if arch=="ARM" and opcode.startswith("ARM_t") else arch
            lists=[tuple(re.findall(r"\b[A-Z][A-Z_0-9]+",v)) for v in (r,w,g)]
            if arch in ("ARM","X86") and (int(branch) or int(indirect)) and arch+"_GRP_JUMP" not in lists[2]:
                lists[2]+= (arch+"_GRP_JUMP",)
            records.append((variant,opcode,insn,lists));constants.add(insn)
            for ls in lists:constants.update(ls)
    syms=sorted(constants)
    with tempfile.TemporaryDirectory() as temp:
        cfile=Path(temp)/"constants.c";exe=Path(temp)/"constants"
        cfile.write_text('#include <capstone/capstone.h>\n#include <stdio.h>\nint main(void) {\n'+
            'static const unsigned values[] = {\n'+',\n'.join(syms)+'\n};\n'+
            'for (size_t i=0;i<sizeof(values)/sizeof(*values);i++) printf("%u\\n", values[i]);\n}\n')
        subprocess.run([os.getenv("CC","cc"),"-I",upstream/"include",cfile,"-o",exe],check=True)
        values=dict(zip(syms,map(int,subprocess.check_output([exe],text=True).splitlines()),strict=True))
    tables=collections.defaultdict(lambda:collections.defaultdict(list))
    for v,opcode,insn,props in records:tables[v][values[insn]].append([tuple(values[x] for x in ls) for ls in props])
    lines=["// Generated from Capstone 5.0.9 mapping tables. Common metadata by public ID.", "use super::Common;"]
    for label,table in sorted(tables.items()):
        lines+=["#[rustfmt::skip]",f"pub(super) static {label}: &[Common] = &["]
        for i in range(max(table)+1):
            rows=table.get(i)
            def shared(field):
                if not rows or any(r[field]!=rows[0][field] for r in rows):return "None"
                return "Some(&["+ ",".join(map(str,rows[0][field]))+"])"
            lines.append("    Common("+", ".join(shared(n) for n in range(3))+"),")
        lines.append("];")
    dest.write_text("\n".join(lines)+"\n")

    from encoding_metadata import emit
    emit(upstream, dest, records, values)
    from arm_metadata import emit as emit_arm
    emit_arm(upstream, dest, records, values)
    from arm_selector import emit as emit_selector
    emit_selector(upstream, dest, records, values)
