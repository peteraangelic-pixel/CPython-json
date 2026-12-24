#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

cc=${CC:-gcc}
arch=${ARCH_FLAG:--march=x86-64-v3}
root=${OUT_DIR:-${TMPDIR:-/tmp}}
mkdir -p "$root"
out=$(mktemp -d "$(realpath "$root")/gcc-pgo-repro.XXXXXX")
printf 'out=%s\n' "$out"
"$cc" --version | head -n 1
printf 'arch=%s\n' "$arch"
flags=(-O3 "$arch" -Wall -Wextra -fopt-info-vec-all)

"$cc" "${flags[@]}" scan_repro.c -o "$out/repro_plain" 2> "$out/vec_plain.txt"
"$out/repro_plain" | tee "$out/bench_plain.txt"

# GCC keys the profile filename on the executable (or object) basename.
# Use the same binary path in both phases and fail if GCC ignores its profile.
"$cc" -O3 "$arch" -fprofile-generate scan_repro.c -o "$out/repro_pgo"
"$out/repro_pgo" --train
test -s "$out/repro_pgo-scan_repro.gcda"
if ! "$cc" "${flags[@]}" -fprofile-use -fprofile-correction \
    -Werror=missing-profile -Werror=coverage-mismatch \
    scan_repro.c -o "$out/repro_pgo" 2> "$out/vec_pgo.txt"; then
    tail -n 40 "$out/vec_pgo.txt" >&2
    exit 1
fi
"$out/repro_pgo" | tee "$out/bench_pgo.txt"
