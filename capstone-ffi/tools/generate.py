#!/usr/bin/env python3
"""Run after prepare-reference.sh. The crate uses the checked-in results at build time."""
from pathlib import Path
import ctypes as c
import json
import os
import re
import subprocess
import sys

root = Path(__file__).resolve().parents[2]
src = root / "capstone-ffi/src"
work = root / "target/stable-abi"
include = work / "upstream/include"
header = include / "capstone/capstone.h"
bindgen = os.getenv("BINDGEN", "bindgen")
raw = subprocess.check_output([bindgen, str(header), "--allowlist-type", "cs_(insn|detail|opt_skipdata|opt_mnem)",
    "--no-layout-tests", "--no-doc-comments", "--no-prepend-enum-name", "--no-derive-debug",
    "--", "-I", str(include)], text=True)
# The C union includes every backend layout. Constants unrelated to the
# supported operations do not change those layouts.
raw = "\n".join(line for line in raw.splitlines() if not line.startswith("pub const ") or
    re.match(r"pub const (?:X86|ARM|ARM64)_(?:OP|SFT|VAS|CC|SETEND|EXT|MB|AVX_BCAST)_", line))
(src / "bindings.rs").write_text(raw+"\n")
lib=work/"reference"/("libcapstone.dylib" if sys.platform=="darwin" else "libcapstone.so")
cs=c.CDLL(str(lib))
lines=["// Generated from the pinned Capstone 5.0.9 public name APIs.", "use std::ffi::CStr;"]
for arch, index, mode in [("ARM",0,0),("ARM64",1,0),("X86",3,8),("XCORE",7,0),("C64X",9,0),("EVM",11,0),("MOS",12,2),("WASM",13,0)]:
    h=c.c_size_t()
    assert cs.cs_open(index,mode,c.byref(h))==0
    for kind, maximum in [("reg",512),("insn",4096),("group",256)]:
        fn=getattr(cs,"cs_"+kind+"_name")
        fn.argtypes=[c.c_size_t,c.c_uint];fn.restype=c.c_char_p
        names=[fn(h,i) for i in range(maximum)]
        while names and not names[-1]:names.pop()
        lines.append(f"pub static {arch}_{kind.upper()}: &[Option<&CStr>] = &[")
        for name in names:
            lines.append("    Some(c"+json.dumps(name.decode("ascii"))+")," if name else "    None,")
        lines.append("];")
    cs.cs_close(c.byref(h))
(src/"names.rs").write_text("\n".join(lines)+"\n")
from metadata import generate
generate(work/"upstream",src/"common.rs")
