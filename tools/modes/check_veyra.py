#!/usr/bin/env python3
"""Apply the production integration patch to a disposable Veyra checkout and test it."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
REVISION = "8ae61009c88d12d9f318e5f8310e10ce94d1613e"
PATCH = Path(__file__).parent / "veyra/opstone-default.patch"


def dependencies(exe, out):
    listing = subprocess.check_output(
        ["otool", "-L", exe] if sys.platform == "darwin" else ["ldd", exe], text=True
    )
    (out / "linked-libraries.txt").write_text(listing)
    symbols = subprocess.check_output(["nm", exe], text=True)
    if "capstone" in listing.lower() or re.search(
        r"\s_?cs_(?:open|disasm|disasm_iter|regs_access|option|close)$", symbols, re.M
    ):
        raise RuntimeError("Capstone found in the packaged executable")


def verify(args, source, env, out):
    def run(*cmd):
        print("+", *cmd, flush=True)
        subprocess.run(cmd, cwd=source, env=env, check=True)

    run("git", "checkout", "--quiet", "--detach", REVISION)
    run("git", "apply", "--check", PATCH)
    run("git", "apply", PATCH)
    if args.engine == "local":
        # Exercise a candidate checkout without changing the production patch's Git pin.
        manifest = source / "Cargo.toml"
        data, n = re.subn(
            r'(?m)^opstone = \{ git = "https://github\.com/Veyra-rust/Opstone\.git",[^\n]+$',
            lambda _: "opstone = { path = " + json.dumps(str(ROOT)) + " }",
            manifest.read_text(),
        )
        if n != 1:
            raise ValueError("expected one production Opstone dependency")
        manifest.write_text(data)
        run("cargo", "tree", "--edges", "normal", "--depth", "1")
    run("cargo", "test", "--locked")
    run("cargo", "build", "--release", "--locked")
    exe = source / "target/release/vra"
    run(
        sys.executable,
        "-u",
        "tests/matrix.py",
        "--vra",
        exe,
        "--cc",
        args.clang,
        "--require-linked",
    )
    if args.corevideo:
        run(
            sys.executable,
            "-u",
            "tests/macho_matrix.py",
            "--vra",
            exe,
            "--cc",
            args.clang,
            "--corevideo",
            args.corevideo.resolve(),
        )
    # The matrix runs the full Mach-O and ARM interworking suites on its own.
    with tempfile.TemporaryDirectory(dir=out) as staging:
        dist = Path(staging)
        run(sys.executable, "ci/package.py", "--out", dist)
        run(sys.executable, "tests/package_smoke.py", dist)
        (archive,) = dist.glob("*.tar.gz")
        with tempfile.TemporaryDirectory() as unpacked:
            shutil.unpack_archive(archive, unpacked)
            (packaged,) = Path(unpacked).glob("*/vra")
            dependencies(packaged, out)
        for f in dist.iterdir():
            shutil.copy2(f, out / f.name)
    for name in ("package_smoke.py", "native_plugin.py"):
        shutil.copy2(source / "tests" / name, out / name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--veyra", type=Path, required=True, help="local Veyra Git checkout"
    )
    parser.add_argument("--output", type=Path, default=ROOT / "target/veyra-check")
    parser.add_argument("--engine", choices=["local", "pinned"], default="local")
    parser.add_argument(
        "--offline", action="store_true", help="use the populated Cargo cache"
    )
    parser.add_argument("--cargo-home", type=Path)
    parser.add_argument(
        "--corevideo", type=Path, help="optional local Mach-O regression image"
    )
    parser.add_argument("--clang", default="clang")
    parser.add_argument(
        "--linker", help="optional path to LLVM's lld multicall executable"
    )
    args = parser.parse_args()
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ)
    if args.cargo_home:
        env["CARGO_HOME"] = str(args.cargo_home.resolve())
    if args.offline:
        env["CARGO_NET_OFFLINE"] = "true"
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        work = Path(tmp)
        if args.linker:
            linker = shutil.which(args.linker)
            if not linker:
                parser.error("unable to locate LLVM lld")
            for name in ("ld.lld", "ld64.lld", "lld-link"):
                (work / name).symlink_to(Path(linker).resolve())
            env["PATH"] = os.pathsep.join((str(work), env["PATH"]))
        source = work / "Veyra"
        subprocess.run(
            [
                "git",
                "clone",
                "--quiet",
                "--no-checkout",
                "--no-hardlinks",
                args.veyra.resolve(),
                source,
            ],
            check=True,
        )
        env["CARGO_TARGET_DIR"] = str(source / "target")
        verify(args, source, env, out)


if __name__ == "__main__":
    main()
