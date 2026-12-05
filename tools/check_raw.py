#!/usr/bin/env python3
"""Compare validity, soft failures, MC opcodes and raw operands independently."""
import argparse
from pathlib import Path
import random
import re
import shutil
import subprocess
import tempfile

from differential import fixtures, PIN, ROOT

DRIVER = """
mod decode;
mod tablegen;
use std::io::{self, BufRead, Write};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line?;
        let (apple, hex) = line.split_once(' ').unwrap();
        let word = u32::from_str_radix(hex, 16).unwrap();
        if let Some(raw) = decode::decode(word, 0, apple == "1") {
            write!(out, "{} {}", raw.opcode, raw.soft_fail as u8)?;
            for operand in raw.operands {
                match operand {
                    decode::RawOperand::Reg(id) => write!(out, " r{id}")?,
                    decode::RawOperand::Imm(value) => write!(out, " i{value}")?,
                }
            }
            writeln!(out)?;
        } else { writeln!(out, "-")?; }
    }
    out.flush()
}
"""


def input_corpus(ref, count, mutate):
    pin = subprocess.check_output(
        ["git", "-C", ref, "rev-parse", "HEAD"], text=True
    ).strip()
    if pin != PIN:
        raise SystemExit(f"Expected reference {PIN}")
    corpus = sorted(
        {
            (
                bool(c.flags & 2),
                int.from_bytes(c.data, "big" if c.flags & 1 else "little"),
            )
            for c in fixtures(ref, [])
            if len(c.data) == 4
        }
    )
    print(f"{len(corpus)} distinct fixture instructions and modes")
    if mutate:
        mutations = sorted(
            {(a, w ^ (1 << b)) for a, w in corpus for b in range(32)} - set(corpus)
        )
        corpus.extend(mutations)
        print(f"{len(mutations)} distinct single-bit variants")
    rng = random.Random(0x452646)
    corpus.extend((bool(i % 2), rng.getrandbits(32)) for i in range(count))
    print(f"{count} sampled words from seed 0x452646")
    return corpus


def check(ref, count, mutate):
    corpus = input_corpus(ref, count, mutate)
    # Compile the exact decoder sources with their normal module layout, without
    # exporting private MC types from the crate's stable disassembly API.
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        module = ROOT / "src/aarch64/decode"
        shutil.copyfile(module.with_suffix(".rs"), tmp / "decode.rs")
        shutil.copytree(module, tmp / "decode")
        shutil.copyfile(ROOT / "src/tablegen.rs", tmp / "tablegen.rs")
        shutil.copytree(ROOT / "src/tablegen", tmp / "tablegen")
        (tmp / "main.rs").write_text(DRIVER)
        probe = tmp / "raw_probe"
        subprocess.run(
            [
                "rustc",
                "--edition=2021",
                "-O",
                "-C",
                "overflow-checks=on",
                "-C",
                "debug-assertions=on",
                tmp / "main.rs",
                "-o",
                probe,
            ],
            check=True,
        )
        oracle = ROOT / "target/reference/reference"
        matched = decoded = illegal = 0
        opcodes = set()
        for start in range(0, len(corpus), 16384):
            batch = corpus[start : start + 16384]
            data = "".join(
                f"{int(apple)} {word:08x}\n" for apple, word in batch
            ).encode()
            want = subprocess.check_output([oracle, "raw"], input=data).splitlines()
            got = subprocess.check_output([probe], input=data).splitlines()
            for inp, expected, actual in zip(batch, want, got, strict=True):
                if expected != b"-":
                    opcode, flag, *_ = expected.split()
                    decoded += 1
                    illegal += flag == b"1"
                    opcodes.add(opcode)
                if expected == actual:
                    matched += 1
                else:
                    print(
                        f"apple={int(inp[0])} word={inp[1]:08x} reference={expected!r} rust={actual!r}"
                    )
        print(
            f"{matched}/{len(corpus)} matched, {decoded} decoded, {illegal} soft failures, {len(opcodes)} distinct internal opcodes"
        )
        # Multiple decode leaves may select the same LLVM instruction.
        arch = ref / "arch/AArch64"
        table = (arch / "AArch64GenDisassemblerTables.inc").read_text()
        leaves = set(re.findall(r"MCD_OPC_(?:Try)?Decode,.*?// Opcode: (\w+)", table))
        instrs = (arch / "AArch64GenInstrInfo.inc").read_text().split("};", 1)[0]
        ids = {
            int(i): name for name, i in re.findall(r"AArch64_(\w+)\s*=\s*(\d+)", instrs)
        }
        missing = sorted(leaves - {ids[int(op)] for op in opcodes})
        print(
            f"{len(leaves)-len(missing)}/{len(leaves)} decoder leaf opcodes exercised"
        )
        if missing:
            print("Unobserved:", ", ".join(missing))
        if matched != len(corpus):
            raise SystemExit(1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=Path("/Volumes/owc/capstone"))
    parser.add_argument("--random-count", type=int, default=120000)
    parser.add_argument(
        "--mutate",
        action="store_true",
        help="flip each bit of every distinct fixture word",
    )
    args = parser.parse_args()
    check(args.reference, args.random_count, args.mutate)
