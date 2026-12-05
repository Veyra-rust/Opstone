#!/usr/bin/env python3
"""Compile unmodified 5.0.9 clients twice; compare exit status and stdout."""
import argparse
import difflib
import json
import os
import re
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parents[2]
work = root / "target/stable-abi"
src = work / "upstream"
out = work / "clients"
out.mkdir(parents=True,exist_ok=True)
profiles = tuple(sorted({macro for program in ("test_basic", "test_iter", "test_detail")
                         for macro in re.findall(r"^#ifdef CAPSTONE_HAS_(\w+)",
                            (src / "tests" / (program + ".c")).read_text(), re.M)}))
cases = [
    ("all-basic", "test_basic", profiles),
    ("all-iter", "test_iter", profiles),
    ("all-detail", "test_detail", profiles),
    ("mnemonic", "test_customized_mnem", ()),
    ("arm64-basic", "test_basic", ("ARM64",)),
    ("arm-basic", "test_basic", ("ARM",)),
    ("arm64-iter", "test_iter", ("ARM64",)),
    ("arm-iter", "test_iter", ("ARM",)),
    ("arm64-detail", "test_arm64", ()),
    ("arm-detail", "test_arm", ()),
    ("skipdata", "test_skipdata", ("ARM", "X86")),
    ("x86-basic", "test_basic", ("X86",)),
    ("x86-iter", "test_iter", ("X86",)),
    ("x86-detail", "test_x86", ()),
    ("evm-basic", "test_basic", ("EVM",)),
    ("evm-iter", "test_iter", ("EVM",)),
    ("evm-detail", "test_evm", ()),
    ("mos-basic", "test_basic", ("MOS65XX",)),
    ("mos-iter", "test_iter", ("MOS65XX",)),
    ("mos-detail", "test_mos65xx", ()),
    ("wasm-basic", "test_basic", ("WASM",)),
    ("wasm-iter", "test_iter", ("WASM",)),
    ("wasm-detail", "test_wasm", ()),
    ("bpf-basic", "test_basic", ("BPF",)),
    ("bpf-iter", "test_iter", ("BPF",)),
    ("bpf-detail", "test_bpf", ()),
    ("m68k-basic", "test_basic", ("M68K",)),
    ("m68k-detail", "test_m68k", ()),
    ("tricore-iter", "test_iter", ("TRICORE",)),
    ("tricore-detail", "test_tricore", ()),
    ("xcore-basic", "test_basic", ("XCORE",)),
    ("xcore-iter", "test_iter", ("XCORE",)),
    ("xcore-detail", "test_xcore", ()),
    ("ppc-basic", "test_basic", ("POWERPC",)),
    ("ppc-iter", "test_iter", ("POWERPC",)),
    ("ppc-detail", "test_ppc", ()),
    ("systemz-basic", "test_basic", ("SYSZ",)),
    ("systemz-iter", "test_iter", ("SYSZ",)),
    ("systemz-detail", "test_systemz", ()),
    ("sparc-basic", "test_basic", ("SPARC",)),
    ("sparc-iter", "test_iter", ("SPARC",)),
    ("sparc-detail", "test_sparc", ()),
    ("c64x-basic", "test_basic", ("TMS320C64X",)),
    ("c64x-iter", "test_iter", ("TMS320C64X",)),
    ("c64x-detail", "test_tms320c64x", ()),
    ("mips-basic", "test_basic", ("MIPS",)),
    ("mips-iter", "test_iter", ("MIPS",)),
    ("mips-detail", "test_mips", ()),
    ("m680x-basic", "test_basic", ("M680X",)),
    ("m680x-iter", "test_iter", ("M680X",)),
    ("sh-detail", "test_sh", ()),
    ("m680x-detail", "test_m680x", ()),
    ("allocator", None, ()),
    ("riscv-basic","test_basic",("RISCV",)),
    ("riscv-iter","test_iter",("RISCV",)),
    ("riscv-detail","test_riscv",()),
    ("controls", None, ()),
]
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("--strict",action="store_true",help="fail on every output discrepancy")
args=p.parse_args()
truth={}
for label, program, macros in cases:
    source=src/"tests"/(program+".c") if program else root/"capstone-ffi/tests"/("allocator.c" if label=="allocator" else "public.c")
    if not source.is_file():
        raise SystemExit(f"missing {label} client: {source}")
    outputs={}
    for engine, library in [("reference",work/"reference/libcapstone.a"), ("rust",work/"rust/release/libcapstone.a")]:
        binary=out/(label+"-"+engine)
        flags=["-DCAPSTONE_HAS_"+s for s in macros]
        platformlibs=[] if sys.platform=="darwin" else ["-ldl","-lpthread","-lm"]
        subprocess.run([os.getenv("CC","cc"),"-std=c11","-I",src/"include",*flags,source,library,*platformlibs,"-o",binary],check=True)
        proc=subprocess.run([binary],capture_output=True,text=True,timeout=10)
        outputs[engine]=(proc.returncode,proc.stdout)
        (out/(label+"-"+engine+".txt")).write_text(proc.stdout+proc.stderr)
    left,right=outputs["reference"],outputs["rust"]
    diff=list(difflib.unified_diff(left[1].splitlines(),right[1].splitlines(),lineterm=""))
    (out/(label+".diff")).write_text("\n".join(diff)+"\n" if diff else "")
    exact=(left==right and left[0]==0)
    truth[label]=dict(reference_exit=left[0],rust_exit=right[0],exact=exact,
                      removed=sum(s.startswith("-") and not s.startswith("---") for s in diff),
                      added=sum(s.startswith("+") and not s.startswith("+++") for s in diff))
    print(label,truth[label])
(out/"summary.json").write_text(json.dumps(truth,indent=2)+"\n")
required={"sh-detail","mnemonic","controls","wasm-basic","wasm-detail"}
if any(not row["exact"] and (args.strict or k in required) for k,row in truth.items()):sys.exit(1)
