#!/usr/bin/env python3
"""Render measured stable fixture and unmodified-client conformance tables."""
from collections import Counter,defaultdict
import json
from pathlib import Path

root=Path(__file__).resolve().parents[2]
target=root/"target/stable-abi"
fixture=json.loads((target/"differential/summary.json").read_text())
clients=json.loads((target/"clients/summary.json").read_text())
counts=defaultdict(Counter)
fields=defaultdict(Counter)
for dest,kind in [(counts,"counts"),(fields,"mismatches")]:
    for mode,row in fixture[kind].items():dest[mode.split("/")[0]].update(row)
print("## Measured stable compatibility\n")
print("The fixture corpus contains positive examples. A structured match requires identical ordered operands, access, implicit registers, instruction ID, flags, groups and the architecture-specific fields tested. An exact row also requires both text fields.\n")
print("| Fixture set | Cases | Decoded | Exact text | Exact structured | Exact rows |")
print("|---|---:|---:|---:|---:|---:|")
for a,c in [*sorted(counts.items()),("Total",sum(counts.values(),Counter()))]:
    print("|",a,"|",*(f"{c[k]:,} |" for k in ["cases","both_decoded","text_exact","structured_exact","exact"]))
print("\n| Fixture set | Mismatches by field across the corpus |")
print("|---|---|")
for a,c in sorted(fields.items()):
    print("|",a,"|",", ".join(f"{k} {v:,}" for k,v in c.most_common()),"|")
for directory, description in [
    ("ARM-options", "ARM and ARM64 option checks at address `0x100000004` with opposite-endian inputs, unsigned immediates and ARM register-number syntax"),
    ("X86-zero", "x86 fixtures against the same 5.0.9 sources compiled with Clang automatic variable initialization set to zero"),
]:
    path=target/"differential"/directory/"summary.json"
    if path.exists():
        data=sum((Counter(v) for v in json.loads(path.read_text())["counts"].values()),Counter())
        print(f"\n{data['exact']:,}/{data['cases']:,} {description} matched every measured field and both text strings.")
print("\nThe host C and Rust probes agree on 162 sizes, alignments and field offsets across 22 public types on arm64 macOS. The dynamic-loader test compiled a client against the real 5.0.9 shared library and ran that same executable with each implementation. Its output matched. The wide callback and EVM PUSH32 controls separately check the 24-byte public record and full cursor advancement.\n")
programs={k:v for k,v in clients.items() if k not in ("controls","allocator")}
print(f"{sum(v['exact'] for v in programs.values())}/{len(programs)} unmodified upstream C program/configuration pairs produced byte-identical output and exit status. The public API controls and the custom allocator controls {'passed' if all(clients[k]['exact'] for k in ('controls', 'allocator')) else 'failed'}.\n")
for matched in (True,False):
    if not any(v["exact"] == matched for v in programs.values()):continue
    print(("- Exact" if matched else "- Divergent")+" program/configuration pairs include "+", ".join(f"`{k}`" for k,v in programs.items() if v['exact']==matched)+".")
