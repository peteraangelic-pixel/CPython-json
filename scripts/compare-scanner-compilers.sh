#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
root=$PWD
baseline_source=$(realpath "$1")
runtime=$(realpath "$2")
corpus=$(realpath "$3")
shift 3
if (($# == 0)); then
    printf '%s\n' 'Supply at least one GCC compiler executable.' >&2
    exit 2
fi
expected=e67114d12f1301e507ca75b86ab199cafaa92c41
case "${SCANNER_TARGET:-}" in
    '') target_flags=() ;;
    x86-64|x86-64-v2|x86-64-v3|x86-64-v4) target_flags=("-march=$SCANNER_TARGET") ;;
    *)
        printf 'Unsupported SCANNER_TARGET %s\n' "$SCANNER_TARGET" >&2
        exit 2
        ;;
esac
test "$(git -C "$baseline_source" rev-parse HEAD)" = "$expected"
if ! git -C "$baseline_source" diff --quiet "$expected" -- Modules/_json.c; then
    printf '%s\n' 'Expected a clean baseline _json.c.' >&2
    exit 1
fi

mkdir -p work
out=$(mktemp -d "$root/work/scanner-compilers-XXXXXXXX")
echo "Results directory $out"
git -C "$baseline_source" show "$expected:Modules/_json.c" > "$out/base.c"
# Apply only the source hunk. Test code is shared by the experiment.
git -C "$baseline_source" apply --include=Modules/_json.c --check "$root/deliverables/cpython-json.patch"
mkdir "$out/patched-source" "$out/patched-source/Modules"
cp "$out/base.c" "$out/patched-source/Modules/_json.c"
git -C "$out/patched-source" init -q
git -C "$out/patched-source" apply --include=Modules/_json.c "$root/deliverables/cpython-json.patch"
patched_source="$out/patched-source/Modules/_json.c"
suffix=$("$runtime/python" -c 'import sysconfig; print(sysconfig.get_config_var("EXT_SUFFIX"))')
{
    uname -a
    lscpu
    "$runtime/python" -VV
    printf 'CPython %s\n' "$expected"
    printf 'LAB_ROUNDS=%s\n' "${LAB_ROUNDS:-12}"
    printf 'SCANNER_TARGET=%s\n' "${SCANNER_TARGET:-default}"
    taskset -pc "$$"
    sha256sum "$out/base.c" "$patched_source" "$corpus"
} > "$out/environment.txt"

for compiler in "$@"; do
    label=$(basename "$compiler")
    compiler=$(command -v "$compiler")
    mkdir "$out/$label"
    "$compiler" --version > "$out/$label/version.txt"
    "$compiler" "${target_flags[@]}" -Q --help=target > "$out/$label/target.txt"
    for mode in default no-loop-vectorize; do
        flags=("${target_flags[@]}")
        if [[ $mode == no-loop-vectorize ]]; then flags+=(-fno-tree-loop-vectorize); fi
        for variant in base patched; do
            source="$out/base.c"
            if [[ $variant == patched ]]; then source=$patched_source; fi
            output="$out/$label/$mode/$variant"
            mkdir -p "$output"
            make -C "$runtime" -f Makefile -f "$root/scripts/scanner-compiler.mk" scanner-module \
                "SCANNER_SOURCE=$source" "SCANNER_OUTPUT=$output" "SCANNER_FLAGS=${flags[*]}" \
                "CC=$compiler" > "$output/build.log" 2> "$output/vectorization.txt"
            objdump -dSl --disassemble=scanstring_unicode "$output/_json$suffix" \
                > "$output/scanstring.asm"
            PYTHONPATH="$output" JSON_MODULE_SUFFIX="$suffix" "$runtime/python" -c \
                'import _json, os; assert os.path.samefile(_json.__file__, os.path.join(os.environ["PYTHONPATH"], "_json" + os.environ["JSON_MODULE_SUFFIX"]))'
            PYTHONPATH="$output" "$runtime/python" -m test test_json > "$output/test-json.txt" 2>&1
        done
    done
done

lab="$root/target/release/cpython-json-lab"
cargo build --release --locked
measure() {
    "$lab" paired "$corpus" "$out/$label/$1.json" "$runtime/python" \
        "$out/$label/$2/_json$suffix" "$out/$label/$3/_json$suffix"
}
for compiler in "$@"; do
    label=$(basename "$compiler")
    measure default-patch default/base default/patched
    measure no-loop-vectorization-patch no-loop-vectorize/base no-loop-vectorize/patched
    measure baseline-loop-vectorization no-loop-vectorize/base default/base
done

# Keep large build intermediates outside the uploaded diagnostics.
printf '%s\n' "$out" > work/scanner-compiler-results.txt
