#!/bin/sh
set -eu
out=target/reference-modes/corpus
mkdir -p "$out"
for mode in arm thumb x32 x64; do
    case "$mode" in
        arm) set -- --target=armv7-none-eabi -marm ;;
        thumb) set -- --target=armv7-none-eabi -mthumb ;;
        x32) set -- --target=i686-none-elf ;;
        x64) set -- --target=x86_64-none-elf ;;
    esac
    "${CLANG:-clang}" "$@" -O2 -fno-vectorize -fno-slp-vectorize -ffreestanding \
        -fno-stack-protector -fno-pic -c tests/reference/modes/workload.c -o "$out/$mode.o"
    "${LLVM_OBJCOPY:-llvm-objcopy}" -O binary --only-section=.text "$out/$mode.o" "$out/$mode.bin"
    python3 -c 'import sys,textwrap; print("\n".join(textwrap.wrap(open(sys.argv[1],"rb").read().hex(), 64)))' \
        "$out/$mode.bin" >"tests/reference/modes/$mode.hex"
done
