#!/usr/bin/env bash
set -euo pipefail

experiment=$(cd "$(dirname "$0")" && pwd)
cd "$experiment/../.."
runtime=$(realpath "$1")
corpus=$(realpath "$2")
out=$(realpath "$3")
shift 3
if (($# == 0)); then
    set -- --pgo --timeout=1200
fi
compiler=${CC:-gcc}
cpu=$(awk '/^Cpus_allowed_list:/{split($2, cpus, /[,-]/); print cpus[1]}' /proc/self/status)
python="$runtime/python"
lab="$PWD/target/release/cpython-json-lab"
suffix=$("$python" -c 'import sysconfig; print(sysconfig.get_config_var("EXT_SUFFIX"))')
source=$("$python" -c 'import sysconfig; print(sysconfig.get_config_var("abs_srcdir"))')
expected=e67114d12f1301e507ca75b86ab199cafaa92c41
test "$(git -C "$source" rev-parse HEAD)" = "$expected"
git -C "$source" diff --quiet "$expected" -- Modules/_json.c
mkdir -p "$out"
if [[ -e "$out/build" ]]; then
    printf 'Expected a fresh output directory: %s\n' "$out" >&2
    exit 1
fi
{
    uname -a
    lscpu
    "$compiler" --version
    "$python" -VV
    printf 'CPython %s\npinned_cpu=%s\n' "$expected" "$cpu"
    printf 'training_arg=%q\n' "$@"
    sha256sum "$source/Modules/_json.c" "$corpus"
} > "$out/environment.txt"

build() {
    local mode=$1 phase=$2 link_flags=$3
    shift 3
    make -C "$runtime" -f Makefile -f "$experiment/scanner.mk" scanner-module \
        "CC=$compiler" "SCANNER_FLAGS=$*" "SCANNER_LINK_FLAGS=$link_flags" \
        "SCANNER_OUTPUT=$out/build/$mode" \
        > "$out/$mode-$phase-command.txt" 2> "$out/$mode-$phase-vec.txt" ||
        { tail -n 40 "$out/$mode-$phase-vec.txt" >&2; return 1; }
}

run_tests() {
    local mode=$1
    shift
    local output="$out/build/$mode"
    PYTHONPATH="$output" EXPECTED_JSON="$output/_json$suffix" taskset -c "$cpu" \
        "$python" -c '
import _json
import os
import runpy
assert os.path.samefile(_json.__file__, os.environ["EXPECTED_JSON"]), _json.__file__
runpy.run_module("test", run_name="__main__", alter_sys=True)
' "$@"
}

for mode in default no-interposition profile profile-no-interposition; do
    mkdir -p "$out/build/$mode"
    flags=(-march=x86-64-v3)
    case "$mode" in
        *no-interposition) flags+=(-fno-semantic-interposition) ;;
    esac
    if [[ "$mode" == profile* ]]; then
        build "$mode" generate -fprofile-generate "${flags[@]}" -fprofile-generate
        run_tests "$mode" "$@" > "$out/$mode-training.txt" 2>&1 ||
            { tail -n 40 "$out/$mode-training.txt" >&2; exit 1; }
        test -s "$out/build/$mode/_json.gcda"
        flags+=(-fprofile-use -fprofile-correction -Werror=missing-profile -Werror=coverage-mismatch)
    fi
    build "$mode" final "" "${flags[@]}"
    run_tests "$mode" test_json > "$out/$mode-test-json.txt" 2>&1 ||
        { tail -n 40 "$out/$mode-test-json.txt" >&2; exit 1; }
    objdump -d -M intel "$out/build/$mode/_json$suffix" | awk '
        /^[[:xdigit:]]+ <.*>:/ { inside = ($0 ~ /<scanstring_unicode([.][^>]*)?>:/) }
        inside { print }
    ' > "$out/$mode-scanstring.asm"
    test -s "$out/$mode-scanstring.asm"
    printf '%s: ' "$mode"
    awk '/(ymm|zmm)[[:digit:]]+/ { count++ } END { print count+0 " ymm/zmm lines" }' \
        "$out/$mode-scanstring.asm"
done | tee "$out/vector-widths.txt"

export RAYON_NUM_THREADS=1
for comparison in default:no-interposition default:profile no-interposition:profile-no-interposition profile:profile-no-interposition; do
    IFS=: read -r before after <<< "$comparison"
    taskset -c "$cpu" "$lab" paired "$corpus" "$out/$before-vs-$after.json" "$python" \
        "$out/build/$before/_json$suffix" "$out/build/$after/_json$suffix"
done | tee "$out/report.txt"
