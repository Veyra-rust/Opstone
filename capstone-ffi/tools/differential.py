#!/usr/bin/env python3
"""Compare official 5.0.9 Python binding records from two independently loaded C libraries."""
import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT=Path(__file__).resolve().parents[2]
WORK=ROOT/"target/stable-abi"
UP=WORK/"upstream"
OUT=WORK/"differential"

def records(library, architectures, address, opposite_endian, unsigned, noregname):
    sys.dont_write_bytecode=True
    sys.path.insert(0,str(UP/"bindings/python"))
    os.environ["LIBCAPSTONE_PATH"]=str(library)
    import capstone as cs
    assert Path(cs._cs._name).resolve().parent == library.resolve()
    for arch in architectures:
        for path in sorted((UP/"suite/MC"/arch).glob("*.cs")):
            lines=path.read_text().splitlines()
            archname,mode,syntax=map(str.strip,lines[0].strip("# ").split(","))
            mode_bits=0
            for flag in re.findall(r'CS_MODE_\w+',mode):mode_bits|=getattr(cs,flag)
            if opposite_endian:
                mode_bits ^= cs.CS_MODE_BIG_ENDIAN
                mode += "/opposite-endian"
            if noregname and arch=="ARM":syntax="CS_OPT_SYNTAX_NOREGNAME"
            syntax_bits=getattr(cs,syntax,0)
            for row,line in enumerate(lines[1:],2):
                if not line.strip() or line.lstrip().startswith(("#","//")):continue
                data=bytes(int(t,16) for t in re.split('[,\\s]+',line.split('=')[0].strip()))
                if opposite_endian:
                    unit = 2 if mode_bits & cs.CS_MODE_THUMB else 4
                    data = b"".join(data[n:n+unit][::-1] for n in range(0,len(data),unit))
                case={"address":address,"unsigned":unsigned,"arch":arch,"mode":mode,"syntax":syntax,"location":f"{path.name}:{row}","bytes":data.hex()}
                try:
                    engine=cs.Cs(getattr(cs,archname),mode_bits)
                    engine.detail=True
                    if syntax_bits:engine.syntax=syntax_bits
                    if unsigned:engine.imm_unsigned=True
                except cs.CsError as e:
                    print(json.dumps([case,{"setup":e.errno}]));continue
                i=next(engine.disasm(data,address,1),None)
                if not i:print(json.dumps([case,{"rejected":True}]));continue
                rec=dict(id=i.id,size=i.size,text=[i.mnemonic,i.op_str],read=i.regs_read,write=i.regs_write,groups=i.groups,access=i.regs_access())
                ops=[]
                for op in i.operands:
                    ptype=op.type
                    if ptype==cs.CS_OP_REG:value=op.reg
                    elif ptype==cs.CS_OP_MEM:
                        mem=op.mem;value={k:getattr(mem,k) for k,_ in mem._fields_}
                    elif ptype==cs.CS_OP_FP:value=op.fp
                    else:value=op.imm
                    p=dict(type=ptype,value=value,access=op.access)
                    if arch=="X86":p.update(size=op.size,broadcast=op.avx_bcast,zeroing=op.avx_zero_opmask)
                    else:
                        p.update(shift=[op.shift.type,op.shift.value],lane=op.vector_index)
                        if arch=="ARM":p.update(subtracted=op.subtracted,neon_lane=op.neon_lane)
                        else:p.update(vas=op.vas,ext=op.ext)
                    ops.append(p)
                rec["operands"]=ops
                if arch=="X86":
                    rec["encoding"]={k:getattr(i,k) for k in ["rex","addr_size","modrm","sib","disp","sib_index","sib_scale","sib_base","xop_cc","sse_cc","avx_cc","avx_sae","avx_rm","eflags","modrm_offset","disp_offset","disp_size","imm_offset","imm_size"]}
                    rec["encoding"].update(opcode=list(i.opcode),prefix=list(i.prefix))
                else:
                    rec["flags"]=[i.update_flags,i.cc,i.writeback,i.post_index]
                    if arch=="ARM":rec["flags"].extend([i.usermode,i.vector_size,i.vector_data,i.cps_mode,i.cps_flag,i.mem_barrier])
                print(json.dumps([case,rec],separators=(",",":")))

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--library",type=Path)
    p.add_argument("--reference-library",type=Path,default=WORK/"reference",help="directory containing the pinned reference shared library")
    p.add_argument("--output",type=Path)
    p.add_argument("--arch",action="append",choices=("ARM","AArch64","X86"))
    p.add_argument("--address",type=lambda s:int(s,0),default=0)
    p.add_argument("--opposite-endian",action="store_true",help="reverse ARM words or Thumb halfwords and toggle the endian mode")
    p.add_argument("--unsigned",action="store_true",help="enable CS_OPT_UNSIGNED")
    p.add_argument("--noregname",action="store_true",help="enable ARM register-number syntax")
    p.add_argument("--strict",action="store_true")
    args=p.parse_args()
    architectures=args.arch or ("ARM","AArch64","X86")
    if args.opposite_endian and "X86" in architectures:
        p.error("--opposite-endian requires --arch ARM or --arch AArch64")
    if args.library:
        records(args.library,architectures,args.address,args.opposite_endian,args.unsigned,args.noregname)
        return
    out=args.output or (OUT if not args.arch else OUT/("-".join(args.arch)))
    out.mkdir(exist_ok=True,parents=True)
    flags=["--address",str(args.address)]
    for a in architectures:flags.extend(("--arch",a))
    for option in ("opposite_endian","unsigned","noregname"):
        if getattr(args,option):flags.append("--"+option.replace("_","-"))
    for name,path in [("reference",args.reference_library.resolve()),("rust",WORK/"rust/release")]:
        with (out/(name+".jsonl")).open("w") as sink:
            subprocess.run([sys.executable,__file__,"--library",path,*flags],stdout=sink,check=True)
    stats=defaultdict(Counter);fields=defaultdict(Counter)
    with (out/"reference.jsonl").open() as ref,(out/"rust.jsonl").open() as obs,(out/"mismatches.jsonl").open("w") as sink:
        for r,g in zip(ref,obs,strict=True):
            case,want=json.loads(r);case2,got=json.loads(g);assert case==case2
            key=case["arch"]+"/"+case["mode"]+"/"+case["syntax"];s=stats[key];s["cases"]+=1
            missed=[]
            if want.keys()!=got.keys():
                missed=["setup" if "setup" in got or "setup" in want else "status"]
            else:
                missed=[k for k in want if want[k]!=got[k]]
            for tag,rec in [("ref",want),("rust",got)]:
                if "id" in rec:s[tag+"_decoded"]+=1
            if "id" in want and "id" in got:
                s["both_decoded"]+=1;s["text_exact"]+=int("text" not in missed)
                s["structured_exact"]+=int(not set(missed)-{"text"})
            s["exact"]+=int(not missed)
            if missed:
                fields[key].update(missed)
                print(json.dumps(dict(**case,fields=missed,reference=want,rust=got),separators=(",",":")),file=sink)
    (out/"summary.json").write_text(json.dumps(dict(counts=stats,mismatches=fields),indent=2,sort_keys=True)+"\n")
    total=sum(stats.values(),Counter());print(dict(total))
    if args.strict and total["cases"]!=total["exact"]:sys.exit(1)

if __name__=="__main__":main()
