#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")/../.." && pwd)
ref=${1:-/Volumes/owc/capstone}
out="$root/target/stable-abi"
pin=022575848782a4801fd150fdbc927effcbca0864
test "$(git -C "$ref" rev-parse '5.0.9^{commit}')" = "$pin"
mkdir -p "$out/upstream"
git -C "$ref" archive "$pin" | tar -x -C "$out/upstream"
cmake -S "$out/upstream" -B "$out/reference" -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=ON \
    -DCAPSTONE_ARCHITECTURE_DEFAULT=ON -DCAPSTONE_BUILD_TESTS=OFF -DCAPSTONE_BUILD_CSTOOL=OFF
cmake --build "$out/reference" --parallel
