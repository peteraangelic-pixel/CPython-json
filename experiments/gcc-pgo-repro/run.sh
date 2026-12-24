#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

cc="${CC:-gcc}"
arch="${ARCH_FLAG:--march=x86-64-v3}"
out="${OUT_DIR:-/tmp/gcc-pgo-repro}"
rm -rf "$out"
mkdir -p "$out"

echo "cc=$cc ($($cc --version | head -n 1))"
echo "arch=$arch"

echo "=== 1. Plain -O3 ($arch) ==="
"$cc" -O3 $arch -Wall -Wextra -fopt-info-vec-optimized -fopt-info-vec-missed \
    scan_repro.c -o "$out/repro_plain" 2> "$out/vec_plain.txt"
"$out/repro_plain" | tee "$out/bench_plain.txt"

echo "=== 2. PGO (-fprofile-generate / -fprofile-use) ($arch) ==="
mkdir -p "$out/prof"
"$cc" -O3 $arch -fprofile-generate="$out/prof" scan_repro.c -o "$out/repro_gen"
"$out/repro_gen" --train
"$cc" -O3 $arch -Wall -Wextra -fprofile-use="$out/prof" -fprofile-correction \
    -fopt-info-vec-optimized -fopt-info-vec-missed \
    scan_repro.c -o "$out/repro_pgo" 2> "$out/vec_pgo.txt"
"$out/repro_pgo" | tee "$out/bench_pgo.txt"

echo "=== Vectorization summary (plain vs PGO) ==="
for mode in plain pgo; do
    echo "--- $mode (optimized) ---"
    grep -i "optimized: loop vectorized" "$out/vec_$mode.txt" || echo "(none)"
    echo "--- $mode (missed unsupported control flow) ---"
    grep -i "unsupported control flow" "$out/vec_$mode.txt" || echo "(none)"
    if command -v objdump >/dev/null 2>&1; then
        echo "--- $mode ymm/zmm counts per variant ---"
        for fn in scan_shared_scalar scan_scalar_1byte scan_scalar_2byte scan_scalar_4byte scan_swar_1byte_impl; do
            cnt=$( (objdump -d --disassemble="$fn" "$out/repro_$mode" 2>/dev/null || true) | grep -cE '\b[yz]mm[0-9]+' || true )
            echo "  $fn: ${cnt:-0}"
        done
    fi
done
