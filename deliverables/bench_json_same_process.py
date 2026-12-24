#!/usr/bin/env python3
"""Compare native _json scanners with the interpreter and input held fixed."""

import argparse
import importlib.util
import json
from pathlib import Path
import statistics
import time

from bench_cpython import workloads


def decoder_from(path):
    spec = importlib.util.spec_from_file_location('_json', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    original = json.scanner.make_scanner
    try:
        json.scanner.make_scanner = module.make_scanner
        return json.JSONDecoder()
    finally:
        json.scanner.make_scanner = original


def measure(decode, document, duration=0.07):
    started = time.perf_counter()
    iterations = 0
    while True:
        for _ in range(24):
            decode(document)
        iterations += 24
        elapsed = time.perf_counter() - started
        if elapsed >= duration:
            return elapsed / iterations


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('main', type=Path)
    ap.add_argument('candidate', type=Path)
    ap.add_argument('output', type=Path)
    args = ap.parse_args()
    before, after = [decoder_from(path.resolve()) for path in (args.main, args.candidate)]
    if type(before.scan_once) is type(after.scan_once):
        raise RuntimeError('the two scanner modules were not loaded independently')
    documents, _ = workloads(Path(__file__).resolve().parents[1])
    results = {}
    for case, document in documents.items():
        if before.decode(document) != after.decode(document):
            raise AssertionError(f'output mismatch in {case}')
        measure(before.decode, document)
        measure(after.decode, document)
        pairs = []
        for index in range(12):
            if index % 2:
                current = measure(after.decode, document)
                base = measure(before.decode, document)
            else:
                base = measure(before.decode, document)
                current = measure(after.decode, document)
            pairs.append((base, current))
        results[case] = pairs
        print(case, f'{statistics.median(100 * (1 - new / old) for old, new in pairs):+.1f}%')
    args.output.write_text(json.dumps(results, indent=2) + '\n')


if __name__ == '__main__':
    main()
