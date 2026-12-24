set -eu
root=${1:-/workspace/engine-performance}
for seed in 11 22 33; do
    for variant in main release; do
        taskset -c 1 "$root/build/$variant/python" polymorphism.py "$seed" > "$variant-$seed.csv"
    done
done
