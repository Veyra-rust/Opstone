"""Stable ARM metadata shared within an opcode family and execution mode."""
import re
from collections import defaultdict

def emit(upstream,dest,records,values):
    header=(upstream/"include/capstone/arm.h").read_text()
    def enum(name):
        return re.findall(r'^\s*(ARM_\w+)',header.split("typedef enum "+name+" {",1)[1].split("}",1)[0],re.M)
    data={v.removeprefix("ARM_VECTORDATA_").lower():i for i,v in enumerate(enum("arm_vectordata_type")) if i}
    lines=["// Generated from Capstone 5.0.9's ARM enum and opcode tables.","use super::Common;","pub(super) fn vector_data(name:&str)->u32 { match name {"]
    for name,i in data.items():
        name=re.sub(r'(\d)([fsui])',r'\1.\2',name)
        lines.append(f'    "{name}" => {i},')
    lines+=["    _ => 0,","}}"]
    grouped=defaultdict(list)
    for variant,op,insn,fields in records:
        if variant not in ("ARM","THUMB"):continue
        if op.startswith("ARM_t2"):label="T32"
        elif op.startswith("ARM_t"):label="T16"
        elif "ARM_GRP_NEON" in fields[2]:label="NEON"
        elif op.startswith("ARM_V"):label="VFP"
        else:label="A32"
        grouped[label,values[insn]].append([tuple(values[s] for s in prop) for prop in fields])
    for label in sorted({k[0] for k in grouped}):
        lines+=["#[rustfmt::skip]",f"pub(super) static {label}: &[Common] = &["]
        for i in range(max(v for k,v in grouped if k==label)+1):
            rows=grouped.get((label,i),[])
            vals=[]
            for k in range(3):
                v=rows[0][k] if rows and all(x[k]==rows[0][k] for x in rows) else None
                vals.append("None" if v is None else "Some(&["+ ",".join(map(str,v))+"])")
            lines.append("    Common("+", ".join(vals)+"),")
        lines+=["];"]
    dest.with_name("arm_types.rs").write_text("\n".join(lines)+"\n")
    bindings=(upstream/"bindings/python/capstone/arm_const.py").read_text()
    entries=re.findall(r'^ARM_SYSREG_([A-Z0-9_]+) = (\d+)$',bindings,re.M)
    assert len(entries)>50
    lines=["// Generated from the 5.0.9 public ARM system register enumeration.",
           "pub(super) fn named_register(name:&str)->Option<i32> {Some(match name {"]
    for n,i in entries:
        lines.append(f'    "{n.lower()}" => {i},')
    lines+=["    _ => return None,","})}"]
    table = (upstream / "arch/ARM/ARMGenSystemRegister.inc").read_text()
    body = table.split("MClassSysRegsList[] = {", 1)[1].split("};", 1)[0]
    rows = re.findall(r'\{\s*"([^"]+)",\s*ARM_SYSREG_\w+,\s*0x[\dA-Fa-f]+,\s*(0x[\dA-Fa-f]+)', body)
    lines.append("pub(super) fn mclass_name(sysm: u8) -> Option<&'static str> { Some(match sysm {")
    for name, key in rows:
        value = int(key, 0)
        if value >> 8 == 1:
            lines.append(f'    {value & 255} => "{name}",')
    lines.extend(["    _ => return None,", "})}"])
    dest.with_name("arm_sysregs.rs").write_text("\n".join(lines)+"\n")
    a64=(upstream/"bindings/python/capstone/arm64_const.py").read_text()
    ids=dict(re.findall(r'^(ARM64_(?:IC|DC|TLBI|AT)_\w+) = (\d+)$',a64,re.M))
    table=(upstream/"arch/AArch64/AArch64Mapping.c").read_text().split("sys_op_name_map[]",1)[1].split("};",1)[0]
    rows=re.findall(r'\{\s*(ARM64_(?:IC|DC|TLBI|AT)_\w+),\s*"([^"]+)"',table)
    assert len(rows)>100
    lines=["// Generated from Capstone 5.0.9's AArch64 system operation enumerations.",
           "pub(super) fn public_value(name:&str)->u32 { match name {"]
    for key,n in rows:lines.append(f'    "{n}" => {ids[key]},')
    lines+=["    _ => 0,","}}"]
    dest.with_name("arm64_sysops.rs").write_text("\n".join(lines)+"\n")
