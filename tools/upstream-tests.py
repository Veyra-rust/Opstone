#!/usr/bin/env python3
"""Run the pinned checkout's actual Python expected-result tests for AArch64."""
from collections import Counter
import logging
import os
from pathlib import Path
import sys

import yaml

root = Path(__file__).resolve().parents[1]
ref = Path(sys.argv[1] if len(sys.argv) > 1 else "/Volumes/owc/capstone").resolve()
sys.dont_write_bytecode = True
os.environ["LIBCAPSTONE_PATH"] = str(root / "target/reference")
sys.path[:0] = [
    str(ref / "bindings/python"),
    str(ref / "bindings/python/cstest_py/src"),
]
import capstone
from cstest_py.cstest import TestCase  # noqa: E402

if Path(capstone._cs._name).resolve().parent != (root / "target/reference").resolve():
    raise SystemExit("Expected the shared library from tools/build-reference.sh")
logging.getLogger("__name__").setLevel(logging.ERROR)
counts = Counter()
for path in sorted((ref / "tests").rglob("*.yaml")):
    text = path.read_text()
    if "aarch64" not in text.lower() and "arm64" not in text.lower():
        continue
    doc = yaml.load(text, Loader=getattr(yaml, "CSafeLoader", yaml.SafeLoader))
    for i, case in enumerate(doc["test_cases"], 1):
        if case["input"]["arch"].lower() in (
            "cs_arch_aarch64",
            "cs_arch_arm64",
            "aarch64",
            "arm64",
        ):
            status = TestCase(case).test().name
            counts[status] += 1
            if status not in ("SUCCESS", "SKIPPED"):
                print(f"{status} {path.relative_to(ref)}#{i}")
print(dict(counts))
if counts["FAILED"] or counts["ERROR"]:
    sys.exit(1)
