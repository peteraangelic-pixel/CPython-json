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
catalog=${SCANNER_PATCH_CATALOG:-}
if [[ -n "$catalog" ]]; then
    catalog=$(realpath "$catalog")
    printf '%s  %s\n' a73e7a883f6ea8de113dff59702975e60119b4b58d451d518a929f31c92e2059 "$catalog" | sha256sum --check
    export PYTHONHASHSEED=42
    set -- --randseed=42 "$@"
fi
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
    if [[ -n "$catalog" ]]; then
        sha256sum "$catalog" deliverables/cpython-json.patch \
            experiments/cpython-json-split-scalar/split-scalar.patch
        printf 'PYTHONHASHSEED=%s\n' "$PYTHONHASHSEED"
    fi
} > "$out/environment.txt"

build() {
    local mode=$1 phase=$2 link_flags=$3
    shift 3
    make -C "$runtime" -f Makefile -f "$experiment/scanner.mk" scanner-module \
        "CC=$compiler" "SCANNER_FLAGS=$*" "SCANNER_LINK_FLAGS=$link_flags" \
        "SCANNER_OUTPUT=$out/build/$mode" "SCANNER_SOURCE=${module_source:-$source/Modules/_json.c}" \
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

modes=(default no-interposition profile profile-no-interposition)
if [[ -n "$catalog" ]]; then
    modes=(profile-no-interposition profile-patched-no-interposition profile-split-no-interposition)
    mkdir -p "$out/patched/Modules" "$out/patched/Lib/test/test_json"
    cp "$source/Modules/_json.c" "$out/patched/Modules/"
    cp "$source/Lib/test/test_json/test_scanstring.py" "$out/patched/Lib/test/test_json/"
    git -C "$out/patched" init -q
    git -C "$out/patched" apply "$PWD/deliverables/cpython-json.patch"
    mkdir -p "$out/split/Modules"
    cp "$source/Modules/_json.c" "$out/split/Modules/"
    git -C "$out/split" init -q
    git -C "$out/split" apply "$PWD/experiments/cpython-json-split-scalar/split-scalar.patch"
fi
for mode in "${modes[@]}"; do
    module_source="$source/Modules/_json.c"
    if [[ "$mode" == profile-patched-* ]]; then
        module_source="$out/patched/Modules/_json.c"
    elif [[ "$mode" == profile-split-* ]]; then
        module_source="$out/split/Modules/_json.c"
    fi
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
    if [[ "$mode" == profile-patched-* ]]; then
        # Run the regression tests added by the patch with the patched module.
        PYTHONPATH="$out/build/$mode" PATCH_TEST="$out/patched/Lib/test/test_json/test_scanstring.py" \
            "$python" -c '
import os, runpy, unittest
scope = runpy.run_path(os.environ["PATCH_TEST"])
suite = unittest.TestSuite(
    unittest.defaultTestLoader.loadTestsFromTestCase(case)
    for case in scope.values()
    if isinstance(case, type) and issubclass(case, unittest.TestCase)
)
result = unittest.TextTestRunner(verbosity=2).run(suite)
assert result.testsRun and result.wasSuccessful()
' > "$out/$mode-patch-tests.txt" 2>&1 ||
            { tail -n 40 "$out/$mode-patch-tests.txt" >&2; exit 1; }
    fi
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
if [[ -n "$catalog" ]]; then
    for mode in "${modes[@]}"; do
        runner="$out/build/$mode/python-with-module"
        printf '#!/usr/bin/env bash\nexport PYTHONPATH=%q\nexec %q "$@"\n' \
            "$out/build/$mode" "$python" > "$runner"
        chmod +x "$runner"
    done
    base="$out/build/${modes[0]}"
    patched="$out/build/${modes[1]}"
    split="$out/build/${modes[2]}"
    "$lab" check "$base/python-with-module" "$patched/python-with-module" | tee "$out/check-swar.txt"
    "$lab" check "$base/python-with-module" "$split/python-with-module" | tee "$out/check-split.txt"
    "$python" experiments/cpython-json-split-scalar/parity.py "$base/_json$suffix" \
        "$split/_json$suffix" | tee "$out/parity-split.txt"
    taskset -c "$cpu" "$lab" paired "$corpus" "$out/paired-swar.json" "$python" \
        "$base/_json$suffix" "$patched/_json$suffix" "$catalog" | tee "$out/paired-swar.txt"
    taskset -c "$cpu" "$lab" paired "$corpus" "$out/paired-split.json" "$python" \
        "$base/_json$suffix" "$split/_json$suffix" "$catalog" | tee "$out/paired-split.txt"
    LAB_ONLY=json_ascii_text,json_latin1_text,json_bmp_text,json_wide_text,json_mixed_lengths,json_short_fields,json_numbers,json_escaped_text,json_twitter,json_citm_catalog \
        taskset -c "$cpu" "$lab" scanner-bench "$corpus" "$out/bench.json" \
        "$base/python-with-module" "$patched/python-with-module" "$catalog" \
        "$split/python-with-module" | tee "$out/bench.txt"
    exit
fi
for comparison in default:no-interposition default:profile no-interposition:profile-no-interposition profile:profile-no-interposition; do
    IFS=: read -r before after <<< "$comparison"
    taskset -c "$cpu" "$lab" paired "$corpus" "$out/$before-vs-$after.json" "$python" \
        "$out/build/$before/_json$suffix" "$out/build/$after/_json$suffix"
done | tee "$out/report.txt"
