#!/usr/bin/env python3
"""Build pinned C clients once, then load each target library in isolation."""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
PIN = "022575848782a4801fd150fdbc927effcbca0864"
p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--target", required=True, choices=("i686-unknown-linux-gnu", "x86_64-pc-windows-msvc"))
p.add_argument("--reference", required=True, type=Path)
args = p.parse_args()
win = sys.platform == "win32"
if win != ("windows" in args.target):
    p.error("execute on a host that can run the requested target")
reference = args.reference.resolve()
head = subprocess.check_output(["git", "-C", reference, "rev-parse", "HEAD"], text=True).strip()
if head != PIN:
    raise SystemExit(f"expected Capstone {PIN}, found {head}")
out = ROOT / "target/hosts" / args.target
build = out / "reference"
build_type = "Release"
out.mkdir(parents=True, exist_ok=True)
flags = [] if win else ["-DCMAKE_C_FLAGS=-m32", "-DCMAKE_SHARED_LINKER_FLAGS=-m32"]
subprocess.run([
    "cmake", "-G", "Ninja", "-S", reference, "-B", build,
    "-DCMAKE_BUILD_TYPE=Release", "-DBUILD_SHARED_LIBS=ON", "-DBUILD_STATIC_LIBS=OFF",
    "-DCAPSTONE_ARCHITECTURE_DEFAULT=ON",
    "-DCAPSTONE_BUILD_CSTOOL=OFF", "-DCAPSTONE_BUILD_TESTS=OFF", *flags,
], check=True)
subprocess.run(["cmake", "--build", build, "--target", "capstone_shared", "--parallel", "3"], check=True)
subprocess.run([
    "cargo", "build", "--locked", "--offline", "--release", "--manifest-path",
    ROOT / "capstone-ffi/Cargo.toml", "--target", args.target, "--target-dir", out / "rust",
], check=True)
subprocess.run([
    sys.executable, ROOT / "capstone-ffi/tools/layout.py", "--rust-target", args.target,
    *([] if win else ["--cflag=-m32"]),
], check=True)

name = "capstone.dll" if win else "libcapstone.so.5"
libs = {"reference": build / name, "rust": out / "rust" / args.target / "release" / ("capstone.dll" if win else "libcapstone.so")}
for k, src in libs.items():
    dst = out / "run" / k
    dst.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst / name)

# Both copies of a client come from one link against the genuine import library.
# The executable directory contains precisely one candidate DLL/ELF SONAME.
cases = []
for upstream_client in ("test_basic.c", "test_iter.c"):
    source = reference / "tests" / upstream_client
    macros = re.findall(r"^#ifdef CAPSTONE_HAS_(\w+)", source.read_text(), re.M)
    cases.append((source, sorted(set(macros))))
cases += [
    (reference / "tests/test_arm64.c", []),
    (reference / "tests/test_customized_mnem.c", []),
    (ROOT / "capstone-ffi/tests/public.c", []),
    (ROOT / "capstone-ffi/tests/inventory.c", []),
    (ROOT / "capstone-ffi/tests/allocator.c", []),
    (ROOT / "capstone-ffi/tests/allocator_lifecycle.c", []),
    (ROOT / "capstone-ffi/tests/format_clients.c", []),
    (ROOT / "capstone-ffi/tests/dsp_callbacks.c", []),
]
results = {}
for source, archs in cases:
    exe = out / (source.stem + (".exe" if win else ""))
    defines = ["-DCAPSTONE_HAS_" + arch for arch in archs]
    if win:
        command = ["cl", "/nologo", "/std:c11", "/I" + str(reference / "include"),
                   *defines, str(source), str(build / "capstone.lib"), "/Fe:" + str(exe)]
    else:
        command = ["cc", "-m32", "-std=c11", "-I", reference / "include",
                   *defines, source, "-L", build, "-lcapstone", "-Wl,-rpath,$ORIGIN", "-o", exe]
    subprocess.run(command, cwd=out, check=True)
    if not win:
        elf = exe.read_bytes()[:5]
        assert elf == b"\x7fELF\x01", f"expected ELF32, got {elf!r}"
    snapshots = []
    for k in libs:
        directory = out / "run" / k
        binpath = directory / exe.name
        shutil.copyfile(exe, binpath)
        binpath.chmod(0o755)
        env = os.environ.copy()
        if not win:
            env.update(LD_LIBRARY_PATH=str(directory), LD_DEBUG="libs")
        arguments = ["defaults"] if source.stem == "inventory" else []
        proc = subprocess.run([binpath, *arguments], cwd=directory, env=env, capture_output=True, check=True)
        if not win and str(directory / name).encode() not in proc.stderr:
            raise SystemExit(f"{exe.name}: dynamic loader did not select {k} library")
        (directory / (source.stem + ".out")).write_bytes(proc.stdout)
        snapshots.append(proc.stdout)
    if not snapshots[0] or snapshots[0] != snapshots[1]:
        raise SystemExit(f"{source.name}: output differs or empty")
    results[source.name] = {"executable_sha256": hashlib.sha256(exe.read_bytes()).hexdigest(),
                            "stdout_sha256":hashlib.sha256(snapshots[0]).hexdigest(),"bytes":len(snapshots[0])}
    print(f"{args.target} {source.name}: {len(snapshots[0])} matching bytes")
# The same executable runs beside each copy of the target DLL or ELF SONAME.
inventory = "inventory.exe" if win else "inventory"
subprocess.run([
    sys.executable, ROOT / "capstone-ffi/tools/inventory.py", "--clients",
    out / "run/reference" / inventory, out / "run/rust" / inventory,
    "--output", out / "inventory-results",
], check=True)
(out/"summary.json").write_text(json.dumps({"target":args.target,"reference":PIN,"clients":results},indent=2)+"\n")
