#!/usr/bin/env python3
"""Stage a versioned runtime, then run one unchanged binary against both engines."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

root=Path(__file__).resolve().parents[2]
work=root/"target/stable-abi"
stage=work/"stage"
lib=stage/"lib"
lib.mkdir(exist_ok=True,parents=True)
shutil.copytree(root/"capstone-ffi/include",stage/"include",dirs_exist_ok=True)
darwin=sys.platform=="darwin"
plain="libcapstone.dylib" if darwin else "libcapstone.so"
versioned="libcapstone.5.dylib" if darwin else "libcapstone.so.5"
for file in (plain,"libcapstone.a"):
    shutil.copy2(work/"rust/release"/file,lib/file)
link=lib/versioned
if not link.exists():link.symlink_to(plain)
runtime="DYLD_LIBRARY_PATH" if darwin else "LD_LIBRARY_PATH"
client=stage/"client"
subprocess.run([os.getenv("CC","cc"),"-std=c11","-I",work/"upstream/include",
    work/"upstream/tests/test_customized_mnem.c","-L",work/"reference","-lcapstone",
    "-Wl,-rpath,"+str(work/"reference"),"-o",client],check=True)
snapshots=[]
for path in (work/"reference",lib):
    proc=subprocess.run([client],capture_output=True,check=True,
                        env={**os.environ,runtime:str(path),"DYLD_PRINT_LIBRARIES":"1","LD_DEBUG":"libs"})
    library_paths = (path, path.resolve())
    assert any((str(p) + "/libcapstone").encode() in proc.stderr for p in library_paths), proc.stderr
    snapshots.append(proc.stdout)
assert snapshots[0]==snapshots[1]
print("The same 5.0.9-linked binary produced identical output with both shared libraries.")
