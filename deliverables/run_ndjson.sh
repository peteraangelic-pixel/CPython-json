#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/.."
mkdir -p build results
python3 deliverables/make_corpora.py
gcc -O3 -Wall -Wextra -c yyjson/src/yyjson.c -o build/yyjson.o
g++ -std=c++17 -O3 -Wall -Wextra -pthread -I yyjson/src -I simdjson/singleheader \
    deliverables/ndjson_bench.cpp simdjson/singleheader/simdjson.cpp build/yyjson.o \
    -o build/ndjson_bench
build/ndjson_bench --self-test
for corpus in telemetry twitter; do
    taskset -c 1 build/ndjson_bench "results/${corpus}.ndjson" > "results/ndjson-${corpus}.csv"
done
