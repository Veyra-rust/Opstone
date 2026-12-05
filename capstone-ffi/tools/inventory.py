#!/usr/bin/env python3
"""Measure public stable architecture, open, option and name-query behavior."""
import ctypes as c
import json
from pathlib import Path
import sys

root=Path(__file__).resolve().parents[2]
work=root/"target/stable-abi"
libname="libcapstone.dylib" if sys.platform=="darwin" else "libcapstone.so"
arches=["ARM","ARM64","MIPS","X86","PPC","SPARC","SYSZ","XCORE","M68K","TMS320C64X","M680X","EVM","MOS65XX","WASM","BPF","RISCV","SH","TRICORE"]
modes={0:[0,16,48,64,80,112,1<<31,(1<<31)|16],1:[0,1<<31],3:[0,2,4,8,2|4,4|8,1<<31],7:[0,1,1<<31],11:[0,1,2,1<<31],13:[0,1,1<<31],15:[0,1,2,3,4,5,6,7,8,1<<31],14:[0,1,(1<<31),(1<<31)|1,2],12:[0,2,4,8,16,32,64,96,16|32,0x6e,1<<31]}
options=[(1,n) for n in range(6)]+[(2,3),(5,3),(8,3),(9,3),(3,1)]
results={}
for variant in ("reference","rust/release"):
    lib=c.CDLL(str(work/variant/libname))
    lib.cs_open.argtypes=[c.c_uint,c.c_uint,c.POINTER(c.c_size_t)]
    lib.cs_option.argtypes=[c.c_size_t,c.c_uint,c.c_size_t]
    lib.cs_support.argtypes=[c.c_int]
    lib.cs_support.restype=c.c_bool
    rows={}
    for arch,n in enumerate(arches):
        row={"support":lib.cs_support(arch),"modes":{},"options":{}}
        for mode in modes.get(arch,[0]):
            h=c.c_size_t()
            row["modes"][str(mode)]=lib.cs_open(arch,mode,c.byref(h))
            if not h.value:continue
            if arch in modes and mode==0:
                for key,val in options:row["options"][f"{key}={val}"]=lib.cs_option(h,key,val)
            lib.cs_close(c.byref(h))
        rows[n]=row
    results[variant]=rows
results["summary"]={"available":[k for k,v in results["rust/release"].items() if v["support"]],
                    "missing":[k for k,v in results["rust/release"].items() if not v["support"]]}
(work/"inventory.json").write_text(json.dumps(results,indent=2)+"\n")
print(results["summary"])
