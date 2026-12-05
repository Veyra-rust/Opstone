#!/usr/bin/env python3
"""Compare the pinned Python example, including its known attribute error."""
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "target/stable-abi"
bindings = WORK / "upstream/bindings/python"
script = bindings / "tests/test_sh.py"


def run(library, client):
    env = dict(
        os.environ,
        LIBCAPSTONE_PATH=str(library),
        PYTHONPATH=str(bindings),
        PYTHONDONTWRITEBYTECODE="1",
    )
    code = """from pathlib import Path
import capstone,os,runpy,sys
assert Path(capstone._cs._name).resolve().parent == Path(os.environ['LIBCAPSTONE_PATH']).resolve()
runpy.run_path(sys.argv[1], run_name='__main__')"""
    return subprocess.run(
        [sys.executable, "-c", code, str(client)], env=env, capture_output=True
    )


with TemporaryDirectory() as tmp:
    fixed = Path(tmp) / script.name
    text = script.read_text()
    assert text.count("i.sh_size") == 2
    fixed.write_text(text.replace("i.sh_size", "insn.sh_size"))
    for source in (script, fixed):
        a, b = [run(lib, source) for lib in (WORK / "reference", WORK / "rust/release")]
        assert (a.returncode, a.stdout, a.stderr) == (b.returncode, b.stdout, b.stderr)
        if source == script:
            assert (
                a.returncode and b"'SHOp' object has no attribute 'sh_size'" in a.stderr
            )
            print(
                "Original SH Python client reaches the same upstream attribute error on both libraries."
            )
        else:
            assert a.returncode == 0 and a.stdout and b"ERROR:" not in a.stdout
            print(
                f"SH Python client with the instruction-level size field: {len(a.stdout.splitlines())} lines matched."
            )
