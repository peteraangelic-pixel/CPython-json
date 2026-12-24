#!/usr/bin/env python3
"""Summarize paired samples. Positive percentages indicate lower time."""

import argparse
import csv
import itertools
import json
from pathlib import Path
import statistics


def describe(pairs):
    gains = [100 * (1 - candidate / baseline) for baseline, candidate in pairs]
    return f'{statistics.median(gains):+.1f}% ({min(gains):+.1f}% to {max(gains):+.1f}%)'


def cpython(path):
    data = json.loads(path.read_text())['seconds']
    for case, variants in data.items():
        times = ' / '.join(f'{statistics.median(values) * 1e6:.2f} µs'
                           for values in variants.values())
        print(case, times, describe(zip(variants['main'], variants['candidate'], strict=True)))


def ndjson(path):
    with path.open(newline='') as file:
        data = sorted(csv.DictReader(file), key=lambda row: row['engine'])
    engines = {group: sorted((int(row['round']), float(row['ns_per_row'])) for row in rows)
               for group, rows in itertools.groupby(data, key=lambda row: row['engine'])}
    for name, results in engines.items():
        print(name, f'{statistics.median(time for _, time in results):.2f} ns/row')
    for engine in ('yyjson', 'yyjson_pool'):
        if engine not in engines:
            continue
        pairs = []
        for (a, base), (b, candidate) in zip(engines[engine], engines['yyjson_scratch'], strict=True):
            if a != b:
                raise ValueError('mismatched benchmark round')
            pairs.append((base, candidate))
        print(f'scratch vs {engine}', describe(pairs))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('kind', choices=['cpython', 'ndjson'])
    parser.add_argument('file', type=Path)
    args = parser.parse_args()
    {'cpython': cpython, 'ndjson': ndjson}[args.kind](args.file)
