"""Generate the stable ARM opcode and operand-access lookup used by C detail."""
from pathlib import Path
import re
import os
import subprocess
import tempfile

BYTECODES="ExtractField FilterValue CheckField CheckPredicate Decode TryDecode SoftFail Fail".split()

def emit(upstream,dest,records,values):
    arm=upstream/"arch/ARM"
    src=(arm/"ARMGenDisassemblerTables.inc").read_text()
    out=dest.parent/"arm_encoding"
    out.mkdir(exist_ok=True)
    for name,body in re.findall(r'static const uint8_t DecoderTable(\w+)\[\] = \{(.*?)\};',src,re.S):
        data=re.sub(r'/\*.*?\*/|//[^\n]*','',body,flags=re.S)
        seq=[t.strip() for t in data.split(',') if t.strip()]
        (out/(name+".bin")).write_bytes(bytes(BYTECODES.index(t[8:])+1 if t.startswith("MCD_OPC_") else int(t,0) for t in seq))
    names=dict((n,int(v)) for n,v in re.findall(r'^\s*(ARM_\w+)\s*=\s*(\d+)',(arm/"ARMGenInstrInfo.inc").read_text(),re.M))
    access_src=(arm/"ARMMappingInsnOp.inc").read_text()
    access={}
    for n,seq in re.findall(r'\{\s*/\*\s*(ARM_\w+),.*?\*/[^{}]*\{([^}]+)\}',access_src,re.S):
        access[n]=tuple((1 if 'CS_AC_READ' in x else 0)|(2 if 'CS_AC_WRITE' in x else 0) for x in seq.split(','))
    printer=(arm/"ARMInstPrinter.c").read_text().split("void ARM_post_printer(",1)[1].split("// check if this insn requests update flags",1)[0]
    writeback={}
    for block in printer.split("break;"):
        cases=re.findall(r"case (ARM_\w+):",block)
        if cases and "arm.writeback = true" in block:
            writeback.update((op,3 if "arm.post_index = true" in block else 1) for op in cases)
    indices=[(0,0,0)]*(max(names.values())+1); unique={}
    for variant,opcode,insn,fields in records:
        if variant not in ("ARM","THUMB") or opcode not in names:continue
        key=tuple(tuple(values[s] for s in ls) for ls in fields)+(access.get(opcode,()),)
        index=unique.setdefault(key,len(unique)+1)
        indices[names[opcode]]=(values[insn],index,writeback.get(opcode,0))
    rows=["// Generated from the 5.0.9 ARM opcode detail tables.","use super::super::EncodingMeta;",
        "#[rustfmt::skip]","pub(super) const RECORDS: &[EncodingMeta]=&[","    EncodingMeta(&[],&[],&[],&[]),"]
    for key in unique:rows.append("    EncodingMeta("+", ".join("&["+ ",".join(map(str,ls))+"]" for ls in key)+"),")
    rows+=["];","#[rustfmt::skip]","pub(super) const IDS: &[(u16,u16,u8)] = &["]
    for n in range(0,len(indices),16):rows.append("    "+",".join(f"({i},{j},{w})" for i,j,w in indices[n:n+16])+",")
    rows+=["];"]
    policy=(arm/"ARMDisassembler.c").read_text().split("bool ARM_getFeatureBits(",1)[1].split('\n}',1)[0]+'\n}'
    conditions=src.split("static bool checkDecoderPredicate(",1)[1].split('\n}',1)[0]
    cases=re.findall(r'case (\d+):\s+return (.*?);',conditions,re.S)
    program=['#include <stdbool.h>','#include <stdio.h>','#define GET_SUBTARGETINFO_ENUM',(arm/'ARMGenSubtargetInfo.inc').read_text(),
             'enum {CS_MODE_THUMB=1,CS_MODE_MCLASS=2,CS_MODE_V8=4};','bool ARM_getFeatureBits('+policy,'int main(void){']
    for n,expr in cases:
        expr=expr.replace("MI->csh->mode","mode")
        program.append(" {unsigned mask=0;for(unsigned mode=0;mode<8;mode++) if ("+expr+") mask|=1U<<mode;putchar(mask);}")
    with tempfile.TemporaryDirectory() as tmp:
        p=Path(tmp);c=p/"pred.c";e=p/"pred";c.write_text('\n'.join(program+['}']))
        subprocess.run([os.getenv('CC','cc'),c,'-o',e],check=True)
        (out/"features.bin").write_bytes(subprocess.check_output([e]))
    (out/"data.rs").write_text('\n'.join(rows)+'\n')
