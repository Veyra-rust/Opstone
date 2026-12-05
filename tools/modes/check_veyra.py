#!/usr/bin/env python3
"""Run the pinned Veyra consumer tests against the local Opstone path dependency."""
import argparse
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[2]
REVISION = "7b467f9b2b5bcaa99a316f74de2abd241b77da03"


def replace(path, old, new):
    source = path.read_text()
    if source.count(old) != 1:
        raise ValueError(f"expected one occurrence of {old!r} in {path}")
    path.write_text(source.replace(old, new))


def install_adapter(source):
    manifest = source / "Cargo.toml"
    replace(manifest, 'default = ["legacy-capstone"]', "default = []")
    replace(
        manifest,
        'git = "https://github.com/speedyfriend433/Opstone.git", '
        'rev = "06ea3a14d01f4258398bde6412cc8be6e5085265"',
        "path = " + json.dumps(str(ROOT)),
    )
    # The pinned tests are gated by the old decoder backend even though they
    # only use the public Veyra API. Their contents and assertions are unmodified.
    replace(
        manifest,
        'name = "pipeline"\nrequired-features = ["legacy-capstone"]',
        'name = "pipeline"',
    )
    replace(
        source / "src/components.rs",
        '        #[cfg(feature = "legacy-capstone")]\n        for arch in ["arm32"',
        '        for arch in ["arm32"',
    )
    decoder = source / "src/decode.rs"
    replace(decoder, "mod opstone;", "mod opstone;\nmod native_modes;")
    archs = '"arm32" | "thumb" | "x86" | "x86-64"'
    replace(
        decoder,
        '        #[cfg(feature = "legacy-capstone")]\n'
        f"        {archs} => {{\n"
        "            Ok(Box::new(legacy::LegacyDecoder::new(arch, big)?))\n        }",
        f"        {archs} => native_modes::new(arch, big),",
    )
    shutil.copyfile(
        Path(__file__).parent / "veyra/native_modes.rs",
        source / "src/decode/native_modes.rs",
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--veyra", type=Path, required=True, help="local Veyra Git repository"
    )
    parser.add_argument(
        "--output", type=Path, default=ROOT / "target/veyra-integration"
    )
    parser.add_argument(
        "--cargo-home", type=Path, help="writable Cargo cache with Veyra dependencies"
    )
    parser.add_argument(
        "--clang", default="clang", help="clang supporting the ARMv7 target"
    )
    parser.add_argument(
        "--linker",
        default="ld.lld",
        help="path to LLVM ld.lld or its lld multicall binary",
    )
    args = parser.parse_args()
    clang, linker = shutil.which(args.clang), shutil.which(args.linker)
    if not (clang and linker):
        parser.error(
            "set --clang and --linker to available clang and LLVM lld executables"
        )
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    env = {**os.environ, "CARGO_TARGET_DIR": str(output / "build")}
    if args.cargo_home:
        env["CARGO_HOME"] = str(args.cargo_home.resolve())
    tree = subprocess.check_output(["git", "-C", args.veyra, "archive", REVISION])
    with tempfile.TemporaryDirectory(dir=output) as workspace:
        work = Path(workspace)
        source = work / "source"
        with tarfile.open(fileobj=io.BytesIO(tree)) as files:
            files.extractall(source, filter="data")
        install_adapter(source)
        subprocess.run(
            ["cargo", "test", "--offline", "--no-default-features"],
            cwd=source,
            env=env,
            check=True,
        )
        # LLVM lld selects the ELF frontend by the name it was invoked with.
        elf_linker = work / "ld.lld"
        elf_linker.symlink_to(Path(linker).resolve())
        spec = importlib.util.spec_from_file_location(
            "arm_matrix", source / "tests/arm_matrix.py"
        )
        matrix = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(matrix)
        objects = work / "objects"
        objects.mkdir()
        matrix.verify(output / "build/debug/vra", clang, elf_linker, objects)


if __name__ == "__main__":
    main()
