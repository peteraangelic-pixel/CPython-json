#!/usr/bin/env python3
"""Interleaved CPython performance comparison. Run from any interpreter >= 3.10."""

import argparse
import itertools
import json
from pathlib import Path
import random
import statistics
import subprocess
import sys
import time


def workloads(root):
    rng = random.Random(42)
    paragraph = 'The temperature reading was successfully reported by the sensor. '
    api = {'status': 'ok', 'seq': 3, 'value': 23.625, 'active': True}
    documents = {
        'json_small': json.dumps(api),
        'json_short_fields': json.dumps([dict(api, seq=i) for i in range(1200)]),
        'json_numbers': json.dumps([rng.random() for _ in range(4000)]),
        'json_ascii_text': json.dumps([paragraph * 15 for _ in range(70)]),
        'json_latin1_text': json.dumps(['mesure café à côté ' * 60] * 70, ensure_ascii=False),
        'json_wide_text': json.dumps(['zażółć gęślą jaźń 🐍 ' * 50] * 70, ensure_ascii=False),
        'json_escaped_text': json.dumps(['quote:" slash:\\ tab:\t\n' * 40] * 55),
        'json_twitter': (root / 'simdjson/jsonexamples/twitter.json').read_text(encoding='utf-8'),
    }
    args = {
        'startup_no_site': ['-S', '-c', 'pass'],
        'startup_default': ['-c', 'pass'],
        'import_asyncio': ['-c', 'import asyncio'],
        'import_cli_stack': ['-c', 'import argparse, logging, pathlib, tomllib'],
        'import_missing': [str(Path(__file__).resolve()), '--worker-import'],
    }
    return documents, args


def worker_json(encoded):
    document = json.loads(encoded)
    # Each worker decodes identical str input. Retain the output during each
    # call and release it before the following call, as in normal json.loads.
    expected = json.loads(document)
    started = time.perf_counter()
    count = 0
    while True:
        for _ in range(32):
            value = json.loads(document)
            del value
        count += 32
        elapsed = time.perf_counter() - started
        if elapsed >= 0.075:
            break
    assert json.loads(document) == expected
    print(elapsed / count)


def worker_import():
    # An existing directory, already in the finder cache, with a missing module.
    from importlib.machinery import FileFinder, SourceFileLoader, SourcelessFileLoader
    finder = FileFinder(str(Path(__file__).parent), (SourceFileLoader, ['.py']),
                        (SourcelessFileLoader, ['.pyc']))
    name = '_benchmark_missing_module'
    assert finder.find_spec(name) is None
    t = time.perf_counter()
    for _ in range(20_000):
        finder.find_spec(name)
    print((time.perf_counter() - t) / 20_000)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--python', action='append', required=True, metavar='LABEL=PATH')
    ap.add_argument('--rounds', type=int, default=12)
    ap.add_argument('--output', type=Path, required=True)
    opt = ap.parse_args()
    engines = {k: str(Path(v).resolve()) for k, v in (s.split('=', 1) for s in opt.python)}
    docs, args = workloads(Path(__file__).resolve().parents[1])
    rng = random.Random(712)
    samples = {case: {label: [] for label in engines} for case in docs | args}
    orders = list(itertools.permutations(engines))
    for index in range(opt.rounds):
        cases = list(samples)
        rng.shuffle(cases)
        for case in cases:
            for label in orders[index % len(orders)]:
                command = [engines[label]]
                if case in docs:
                    completed = subprocess.run(command + [str(Path(__file__).resolve()), '--worker-json'],
                                               input=json.dumps(docs[case]), text=True,
                                               capture_output=True, check=True)
                    duration = float(completed.stdout)
                elif case == 'import_missing':
                    duration = float(subprocess.check_output(command + args[case], text=True))
                else:
                    times = []
                    for _ in range(6):
                        t = time.perf_counter()
                        subprocess.run(command + args[case], stdout=subprocess.DEVNULL, check=True)
                        times.append(time.perf_counter() - t)
                    duration = statistics.median(times)
                samples[case][label].append(duration)
    opt.output.write_text(json.dumps({'engines': engines, 'seconds': samples}, indent=2) + '\n')
    for case, results in samples.items():
        metrics = '  '.join(f'{label}={statistics.median(values) * 1e6:.2f} µs'
                            for label, values in results.items())
        print(case, metrics)


if __name__ == '__main__':
    if sys.argv[1:] == ['--worker-json']:
        worker_json(sys.stdin.read())
    elif sys.argv[1:] == ['--worker-import']:
        worker_import()
    else:
        main()
