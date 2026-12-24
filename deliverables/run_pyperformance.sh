#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/../work"
for req in pyperf pyperformance build/main/python build/candidate/python; do
    if [[ ! -e "$req" ]]; then
        echo "missing work/$req — see deliverables/REPRODUKCJA.md" >&2
        exit 1
    fi
done

processes="${PYPERF_PROCESSES:-12}"
values="${PYPERF_VALUES:-6}"
warmups="${PYPERF_WARMUPS:-3}"
min_time="${PYPERF_MIN_TIME:-0.05}"
workloads="${PYPERF_WORKLOADS:-json_loads python_startup stdlib_startup}"
order="${PYPERF_ORDER:-main candidate}"
# Support counterbalanced runs by alternating order across passes when requested.
if [[ "${PYPERF_REVERSE:-0}" == 1 ]]; then
    order="candidate main"
fi

export PYTHONPATH="$PWD/pyperf"
mkdir -p results
out=$(mktemp -d results/pyperf-XXXXXXXX)
echo "$out"

{
    echo "order=$order"
    echo "processes=$processes values=$values warmups=$warmups min_time=$min_time"
    python3 -m pyperf system show || true
} > "$out/system.txt"

for workload in $workloads; do
    script="pyperformance/pyperformance/data-files/benchmarks/bm_${workload}/run_benchmark.py"
    for variant in $order; do
        "build/$variant/python" "$script" --inherit-environ=PYTHONPATH \
            --processes "$processes" --values "$values" --warmups "$warmups" \
            --min-time "$min_time" -o "$out/$workload-$variant.json"
    done
    python3 -m pyperf compare_to "$out/$workload-main.json" "$out/$workload-candidate.json"
done
