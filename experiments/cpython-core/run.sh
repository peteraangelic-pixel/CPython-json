set -eu
root=${1:-/workspace/engine-performance}
export PYTHONPATH=$root/pyperf
for run in 1 2; do
    for case in deltablue float raytrace spectral_norm deepcopy go generators richards_super; do
        taskset -c 1 env CORE_PROFILE_OUT="$case-$run.bin" LD_PRELOAD="$PWD/sample-executable.so" "$root/build/main/python" more.py "$case" "$root/pyperformance/pyperformance/data-files/benchmarks" 6
        ./summarize "$root/build/main/python" "$case-$run.bin" >> extra-reproduced.txt
    done
done
