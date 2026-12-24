#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/../work"
export PYTHONPATH="$PWD/pyperf"
mkdir -p results
out=$(mktemp -d results/pyperf-XXXXXXXX)
echo "$out"
for workload in json_loads python_startup stdlib_startup; do
    script="pyperformance/pyperformance/data-files/benchmarks/bm_${workload}/run_benchmark.py"
    for variant in main candidate; do
        "build/$variant/python" "$script" --inherit-environ=PYTHONPATH \
            --processes 6 --values 4 --warmups 2 --min-time 0.045 -o "$out/$workload-$variant.json"
    done
    python3 -m pyperf compare_to "$out/$workload-main.json" "$out/$workload-candidate.json"
done
