"""Join stable metadata to the pinned development decoder's LLVM opcode identifiers."""
from pathlib import Path
import os
import re
import subprocess

def emit(upstream, dest, records, values):
    native = dest.parents[2]
    dev = Path(os.getenv("CAPSTONE", native.parent/"capstone"))
    rev = subprocess.check_output(["git","-C",dev,"rev-parse","HEAD"],text=True).strip()
    if rev != "3fac3cfada378a610c23c39cc027df449c27f5be":
        raise ValueError("CAPSTONE must point to the pinned development checkout")
    a64 = (native/"src/aarch64/data/metadata.inc.rs").read_text().split("static OPCODES:",1)[1]
    native_indices = {
        "ARM64": {"AArch64_"+name:i for i,name in enumerate(re.findall(r'^\("([^"]+)",',a64,re.M))},
        "X86": {name:int(index) for name,index in re.findall(r'^\s*(X86_\w+)\s*=\s*(\d+)',(dev/"arch/X86/X86GenInstrInfo.inc").read_text(),re.M)}
    }
    op_access = {}
    for arch,directory in (("ARM64","AArch64"),("X86","X86")):
        t = (upstream/"arch"/directory/(directory+"MappingInsnOp.inc")).read_text()
        for key,expr in re.findall(r'\{\s*/\*\s*(\w+),[^\n]*?\*/[^{}]*\{([^}]+)\}',t):
            seq=tuple((1 if "CS_AC_READ" in tok else 0)|(2 if "CS_AC_WRITE" in tok else 0) for tok in expr.split(","))
            op_access[key]=seq
    lines=["// Generated from the pinned stable and development Capstone mapping tables.",
           "use super::EncodingMeta;"]
    unique={};indices={}
    for arch,by_name in native_indices.items():
        ids=[0]*(max(by_name.values())+1)
        for v,opcode,insn,props in records:
            if v!=arch or opcode not in by_name:continue
            key=tuple(tuple(values[s] for s in ls) for ls in props)+(op_access.get(opcode,()),)
            ids[by_name[opcode]]=unique.setdefault(key,len(unique)+1)
        indices[arch]=ids
    lines+=["#[rustfmt::skip]","pub(super) static METADATA: &[EncodingMeta] = &[","    EncodingMeta(&[], &[], &[], &[]),"]
    for key in unique:
        lines+=["    EncodingMeta("+", ".join("&["+ ",".join(map(str,ls))+"]" for ls in key)+"),"]
    lines+=["];"]
    for arch,ids in indices.items():
        lines+=["#[rustfmt::skip]",f"pub(super) static {arch}: &[u16] = &["]
        for i in range(0,len(ids),24):lines.append("    "+",".join(map(str,ids[i:i+24]))+",")
        lines+=["];"]
    dest.with_name("encodings.rs").write_text("\n".join(lines)+"\n")
    data=(upstream/"arch/AArch64/AArch64GenSystemOperands.inc").read_text()
    raw=data.split("static const SysReg SysRegsList[] = {",1)[1].split("};",1)[0]
    entries=re.findall(r'\{\s*"([^"]+)",\s*(0x[\dA-Fa-f]+),\s*(true|false),\s*(true|false)',raw)
    lookup=data.split("const SysReg *lookupSysRegByEncoding",1)[1].split("Index[] = {",1)[1].split("};",1)[0]
    indexed=[(int(k,16),entries[int(idx)]) for k,idx in re.findall(r'\{\s*(0x[\dA-Fa-f]+),\s*(\d+)',lookup)]
    assert len(indexed)>900
    lines=["// Capstone 5.0.9 AArch64GenSystemOperands.inc.", "#[rustfmt::skip]",
           "pub(super) static REGISTERS: &[(u16,&str,u8)] = &["]
    for k,(n,val,r,w) in indexed:
        assert int(val,16)==k
        bits=int(r=="true") + 2*int(w=="true")
        lines.append(f'    (0x{k:04x}, "{n}", {bits}),')
    lines+=["];"]
    dest.with_name("sysregs.rs").write_text("\n".join(lines)+"\n")
