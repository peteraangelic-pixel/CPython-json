#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p work/results
cargo build --release --locked
lab=target/release/cpython-json-lab
"$lab" generate work/simdjson/jsonexamples/twitter.json work
sha256sum --check scripts/corpora.sha256
gcc -O3 -Wall -Wextra -c work/yyjson/src/yyjson.c -o work/yyjson.o
g++ -std=c++17 -O3 -Wall -Wextra -pthread -I work/yyjson/src -I work/simdjson/singleheader \
    deliverables/ndjson_bench.cpp work/simdjson/singleheader/simdjson.cpp work/yyjson.o \
    -o work/ndjson_bench
work/ndjson_bench --self-test
for corpus in telemetry twitter; do
    work/ndjson_bench "work/$corpus.ndjson" > "work/results/ndjson-$corpus.csv"
done
"$lab" report work/results/ndjson-{telemetry,twitter}.csv | tee work/results/native.txt
