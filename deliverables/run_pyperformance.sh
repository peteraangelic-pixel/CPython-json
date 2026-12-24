#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/.."
export PYTHONPATH="$PWD/pyperf"
for workload in json_loads python_startup stdlib_startup; do
    script="pyperformance/pyperformance/data-files/benchmarks/bm_${workload}/run_benchmark.py"
    for variant in release main candidate; do
        output="results/pyperf-${workload}-${variant}.json"
        if [[ ! -s "$output" ]]; then
            "build/$variant/python" "$script" --affinity 1 --inherit-environ=PYTHONPATH \
                --processes 6 --values 4 --warmups 2 --min-time 0.045 -o "$output"
        fi
    done
    python3 -m pyperf compare_to "results/pyperf-${workload}-main.json" \
        "results/pyperf-${workload}-candidate.json"
done
