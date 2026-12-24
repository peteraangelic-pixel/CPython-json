#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/.."
python3 deliverables/check_cpython.py build/main/python build/candidate/python
build/candidate/python -m test -j2 test_json test_importlib test_pkgutil test_runpy test_cmd_line
build/ndjson_bench --self-test
