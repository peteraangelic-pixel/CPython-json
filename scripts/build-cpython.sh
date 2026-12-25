#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
commit=e67114d12f1301e507ca75b86ab199cafaa92c41
test_jobs="${TEST_JOBS:-$(nproc)}"
variants="${BUILD_VARIANTS:-main candidate}"
enable_pgo="${CPYTHON_PGO:-0}"
enable_lto="${CPYTHON_LTO:-$enable_pgo}"
run_tests="${CPYTHON_RUN_TESTS:-1}"
for mode in "$enable_pgo" "$enable_lto"; do
    if [[ "$mode" != 0 && "$mode" != 1 ]]; then
        echo "CPYTHON_PGO and CPYTHON_LTO must be 0 or 1" >&2
        exit 1
    fi
done

mkdir -p work/results
cd work

# Record host and toolchain metadata before building.
{
    echo "date_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "cpython_commit=$commit"
    echo "uname=$(uname -a)"
    if [[ -r /etc/os-release ]]; then
        grep -E '^(ID|VERSION_ID|PRETTY_NAME)=' /etc/os-release || true
    fi
    echo "nproc=$(nproc)"
    echo "cc=${CC:-gcc}"
    "${CC:-gcc}" --version | head -n 1 || true
    echo "enable_pgo=$enable_pgo"
    echo "enable_lto=$enable_lto"
    echo "extra_cflags=${EXTRA_CFLAGS:-}"
    echo "variants=$variants"
} | tee results/environment.txt

if [[ -d cpython ]]; then
    echo "work/cpython already exists; remove work/cpython* for a clean build" >&2
    exit 1
fi

git init -q cpython
git -C cpython fetch --depth 1 https://github.com/python/cpython.git "$commit"
git -C cpython checkout --detach FETCH_HEAD
test "$(git -C cpython rev-parse HEAD)" = "$commit"

# Verify each patch applies cleanly on its own before building variants.
for patch in cpython-import.patch cpython-json.patch; do
    git -C cpython apply --check "../../deliverables/$patch"
done

for name in $variants; do
    variant_pgo=$enable_pgo
    variant_lto=$enable_lto
    case "$name" in
        main)
            source_dir=cpython
            ;;
        pgo00|pgo10|pgo01|pgo11)
            source_dir=cpython
            variant_pgo=${name:3:1}
            variant_lto=${name:4:1}
            ;;
        candidate)
            source_dir=cpython-candidate
            git -C cpython worktree add --detach "../$source_dir" HEAD
            git -C "$source_dir" apply ../../deliverables/cpython-{import,json}.patch
            ;;
        import-only)
            source_dir=cpython-import-only
            git -C cpython worktree add --detach "../$source_dir" HEAD
            git -C "$source_dir" apply ../../deliverables/cpython-import.patch
            ;;
        json-only)
            source_dir=cpython-json-only
            git -C cpython worktree add --detach "../$source_dir" HEAD
            git -C "$source_dir" apply ../../deliverables/cpython-json.patch
            ;;
        split-scalar)
            source_dir=cpython-split-scalar
            git -C cpython worktree add --detach "../$source_dir" HEAD
            git -C "$source_dir" apply ../../experiments/cpython-json-split-scalar/split-scalar.patch
            ;;
        *)
            echo "unknown variant: $name (expected main, candidate, import-only, json-only, split-scalar, pgo00, pgo10, pgo01, pgo11)" >&2
            exit 1
            ;;
    esac

    configure_args=(--without-ensurepip)
    if [[ "$variant_pgo" == 1 ]]; then
        configure_args+=(--enable-optimizations)
    fi
    if [[ "$variant_lto" == 1 ]]; then
        configure_args+=(--with-lto)
    fi
    if [[ -n "${EXTRA_CFLAGS:-}" ]]; then
        configure_args+=("CFLAGS=$EXTRA_CFLAGS")
    fi

    mkdir -p "build/$name"
    (
        cd "build/$name"
        "../../$source_dir/configure" "${configure_args[@]}"
        make_args=(-j"$(nproc)")
        verify_json_pgo=${CPYTHON_VERIFY_JSON_PGO:-0}
        if [[ "$verify_json_pgo" == 1 ]]; then
            test "$variant_pgo" = 1
            make_args+=('PROFILE_TASK=-m test --pgo --timeout=1200 --randseed=42')
        fi
        if [[ "$name" == pgo?? || "$verify_json_pgo" == 1 ]]; then
            if ! make "${make_args[@]}" > "../../results/build-$name.log" 2>&1; then
                tail -n 60 "../../results/build-$name.log" >&2
                exit 1
            fi
        else
            make -s -j"$(nproc)"
        fi
        if [[ "$verify_json_pgo" == 1 ]]; then
            test -s Modules/_json.gcda
            build_log="../../results/build-$name.log"
            {
                sha256sum Modules/_json.gcda
                grep -E -- '-fprofile-use .*Modules/_json.c -o Modules/_json.o' "$build_log"
                grep -E 'Using random seed:|Total tests:' "$build_log"
            } > "../../results/profile-$name.txt"
            if grep -E '(_json[.]c|_json[.]gcda).*\[-W(missing-profile|coverage-mismatch)\]' "$build_log"; then
                exit 1
            fi
        fi
        {
            echo "=== $name ==="
            printf 'configure_arg=%q\n' "${configure_args[@]}"
            if [[ "$name" == pgo?? ]]; then
                grep -E '^(PROFILE_TASK|PY_CORE_CFLAGS|PY_STDMODULE_CFLAGS|MODULE__JSON_CFLAGS|CCSHARED|LDSHARED|LTOFLAGS|PGO_PROF_USE_FLAG)[[:space:]]*=' Makefile
                ./python -c 'import _json; print("json_module=" + _json.__file__)'
            fi
            ./python -VV
            ./python -c "import sysconfig; [print(f'{k}={sysconfig.get_config_var(k)!r}') for k in ('CC','CFLAGS','PY_CFLAGS','PY_CFLAGS_NODIST','OPT','LDFLAGS')]"
            sha256sum Modules/_json*.so || true
        } | tee -a ../../results/environment.txt
        if command -v objdump >/dev/null 2>&1; then
            objdump -d -M intel Modules/_json*.so \
                > "../../results/disasm-$name.txt" 2>/dev/null || true
        fi
        # Separate vectorization diagnostics from the timed binary build.
        if [[ "${CAPTURE_VEC_REPORT:-0}" == 1 ]]; then
            "${CC:-gcc}" -c -O3 -fopt-info-vec-optimized -fopt-info-vec-missed \
                -I. -IInclude -I"../../$source_dir/Include" -I"../../$source_dir/Include/internal" \
                -DPy_BUILD_CORE_BUILTIN -fPIC \
                "../../$source_dir/Modules/_json.c" -o /tmp/json-vec-check.o \
                > "../../results/vec-$name.txt" 2>&1 || true
            rm -f /tmp/json-vec-check.o
        fi
        if [[ "$run_tests" == 1 ]]; then
            ./python -m test -j"$test_jobs" test_json test_importlib test_pkgutil test_runpy test_cmd_line
        fi
    )
done
