#!/usr/bin/env python3
"""Compare pinned, unmodified Python clients against separately loaded shared libraries."""
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"
BINDINGS = WORK / "upstream/bindings/python"


def run(library, script):
    env = dict(
        os.environ,
        PYTHONDONTWRITEBYTECODE="1",
        PYTHONPATH=str(BINDINGS),
        LIBCAPSTONE_PATH=str(library),
    )
    code = """import capstone, os, runpy, sys
from pathlib import Path
assert Path(capstone._cs._name).resolve().parent == Path(os.environ['LIBCAPSTONE_PATH']).resolve()
sys.path.insert(0, str(Path(sys.argv[1]).parent))
runpy.run_path(sys.argv[1], run_name='__main__')"""
    return subprocess.check_output([sys.executable, "-c", code, str(script)], env=env)


for script in sorted((BINDINGS / "tests").glob("test_*.py")):
    arch = script.stem.removeprefix("test_")
    if arch == "sh":
        # check_sh_binding.py compares both the original exception and the corrected client.
        continue
    results = []
    for label, directory in (
        ("reference", WORK / "reference"),
        ("rust", WORK / "rust/release"),
    ):
        data = run(directory, script)
        out = WORK / arch
        out.mkdir(exist_ok=True)
        (out / (label + "-python.txt")).write_bytes(data)
        results.append(data)
    if results[0] != results[1] or not results[0] or b"ERROR:" in results[0]:
        raise SystemExit(f"{arch}: binding client output differs or failed")
    print(f"{arch}: {len(results[0].splitlines())} lines matched")
