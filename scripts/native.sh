#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

cc="${CC:-gcc}"
cxx="${CXX:-g++}"
arch_flag=""
if [[ -n "${NATIVE_ARCH:-}" ]]; then
    arch_flag="-march=$NATIVE_ARCH"
fi
scratch_bytes="${SCRATCH_BYTES:-65536}"
rounds="${NDJSON_ROUNDS:-12}"

for dep in work/yyjson/src/yyjson.c work/simdjson/singleheader/simdjson.cpp work/simdjson/jsonexamples/twitter.json; do
    if [[ ! -f "$dep" ]]; then
        echo "missing $dep — see deliverables/REPRODUKCJA.md to clone yyjson and simdjson" >&2
        exit 1
    fi
done

mkdir -p work/results
{
    echo "date_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "uname=$(uname -a)"
    if [[ -r /etc/os-release ]]; then
        grep -E '^(ID|VERSION_ID|PRETTY_NAME)=' /etc/os-release || true
    fi
    echo "nproc=$(nproc)"
    echo "cc=$cc ($($cc --version | head -n 1))"
    echo "cxx=$cxx ($($cxx --version | head -n 1))"
    echo "arch_flag=${arch_flag:-<default>}"
    echo "scratch_bytes=$scratch_bytes"
    echo "rounds=$rounds"
} | tee work/results/environment.txt

cargo build --release --locked
lab=target/release/cpython-json-lab
"$lab" generate work/simdjson/jsonexamples/twitter.json work
sha256sum --check scripts/corpora.sha256

cflags=(-O3 -Wall -Wextra)
if [[ -n "$arch_flag" ]]; then
    cflags+=("$arch_flag")
fi

"$cc" "${cflags[@]}" -c work/yyjson/src/yyjson.c -o work/yyjson.o
"$cxx" -std=c++17 "${cflags[@]}" -pthread -I work/yyjson/src -I work/simdjson/singleheader \
    deliverables/ndjson_bench.cpp work/simdjson/singleheader/simdjson.cpp work/yyjson.o \
    -o work/ndjson_bench
work/ndjson_bench --self-test --scratch-bytes "$scratch_bytes"

if [[ "${RUN_SANITIZERS:-0}" == 1 ]]; then
    san_flags=(-O1 -g -fno-omit-frame-pointer -fsanitize=address,undefined)
    "$cc" "${san_flags[@]}" -c work/yyjson/src/yyjson.c -o work/yyjson-san.o
    "$cxx" -std=c++17 "${san_flags[@]}" -pthread -I work/yyjson/src -I work/simdjson/singleheader \
        deliverables/ndjson_bench.cpp work/simdjson/singleheader/simdjson.cpp work/yyjson-san.o \
        -o work/ndjson_bench_san
    work/ndjson_bench_san --self-test --scratch-bytes "$scratch_bytes"
    echo "sanitizer self-test passed"
fi

for corpus in telemetry twitter; do
    work/ndjson_bench --scratch-bytes "$scratch_bytes" --rounds "$rounds" "work/$corpus.ndjson" \
        > "work/results/ndjson-$corpus.csv"
done
"$lab" report work/results/ndjson-{telemetry,twitter}.csv | tee work/results/native.txt
