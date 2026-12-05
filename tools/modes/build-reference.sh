#!/bin/sh
set -eu
ref=${1:-/Volumes/owc/capstone}
build=${2:-target/reference-modes}
pin=3fac3cfada378a610c23c39cc027df449c27f5be
test "$(git -C "$ref" rev-parse HEAD)" = "$pin" || { echo "Reference HEAD differs from $pin" >&2; exit 1; }
git -C "$ref" diff --quiet HEAD -- || { echo "Tracked upstream sources differ from the pin" >&2; exit 1; }
cmake -S "$ref" -B "$build" -DCMAKE_BUILD_TYPE=Release -DCAPSTONE_BUILD_MACOS_THIN=ON \
    -DCAPSTONE_ARCHITECTURE_DEFAULT=OFF -DCAPSTONE_ARM_SUPPORT=ON -DCAPSTONE_X86_SUPPORT=ON \
    -DCAPSTONE_BUILD_SHARED_LIBS=ON -DCAPSTONE_BUILD_LEGACY_TESTS=OFF -DCAPSTONE_BUILD_CSTOOL=ON
cmake --build "$build" --config Release --parallel
"${CC:-cc}" -std=c11 -DNDEBUG -O3 -D_POSIX_C_SOURCE=200809L -DCAPSTONE_HAS_ARM -DCAPSTONE_HAS_X86 \
    -DCAPSTONE_USE_SYS_DYN_MEM -I"$ref/include" -I"$ref" tools/reference.c "$build/libcapstone.a" -o "$build/reference"
