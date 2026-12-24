#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
commit=e67114d12f1301e507ca75b86ab199cafaa92c41
mkdir -p work
cd work
git init -q cpython
git -C cpython fetch --depth 1 https://github.com/python/cpython.git "$commit"
git -C cpython checkout --detach FETCH_HEAD
test "$(git -C cpython rev-parse HEAD)" = "$commit"
git -C cpython worktree add --detach ../cpython-candidate HEAD
git -C cpython-candidate apply ../../deliverables/cpython-{import,json}.patch
for name in main candidate; do
    source_dir=cpython
    if [[ $name == candidate ]]; then source_dir=cpython-candidate; fi
    mkdir -p "build/$name"
    (
        cd "build/$name"
        "../../$source_dir/configure" --without-ensurepip
        make -s -j"$(nproc)"
        ./python -m test -j2 test_json test_importlib test_pkgutil test_runpy test_cmd_line
    )
done
