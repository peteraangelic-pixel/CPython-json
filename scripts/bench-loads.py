#!/usr/bin/env python3
"""End-to-end json.loads microbenchmark with interleaved AB/BA rounds.

    python3 scripts/bench-loads.py <corpora dir> <rounds> <label>=<interpreter> ...

Every round runs each interpreter in a fresh process and alternates the order
(AB, BA), so drift on a shared machine hits both variants. For every corpus the
script prints the median cost per load for each label and, for the labels after
the first, the median paired change with the number of rounds won.

The rules from docs/PLAN.md apply: pin the process set to one CPU
(taskset -c 1), keep the number of rounds balanced (a multiple of the number of
variants), and treat the first label as the base of the comparison. The numbers
are for local selection only; the confirmation series runs in Actions with
PGO and LTO.
"""
import json
import os
import statistics
import subprocess
import sys

BENCH = r'''
import json, sys, time, gc
path, loops = sys.argv[1], int(sys.argv[2])
with open(path, "rb") as f:
    raw = f.read()
doc = raw.decode("utf-8")
loads = json.loads
gc.disable()
best = None
for _ in range(5):
    t0 = time.perf_counter()
    for _ in range(loops):
        loads(doc)
    dt = time.perf_counter() - t0
    best = dt if best is None else min(best, dt)
print(best / loops)
'''


def run(python, path, loops):
    out = subprocess.run([python, '-c', BENCH, path, str(loops)],
                         capture_output=True, text=True, check=True)
    return float(out.stdout.strip())


def main():
    corpora_dir = sys.argv[1]
    rounds = int(sys.argv[2])
    variants = [arg.split('=', 1) for arg in sys.argv[3:]]
    docs = sorted(os.listdir(corpora_dir))
    for doc in docs:
        path = os.path.join(corpora_dir, doc)
        size = os.path.getsize(path)
        loops = max(3, min(20000, int(25_000_000 / max(size, 1))))
        samples = {label: [] for label, _ in variants}
        for r in range(rounds):
            order = variants if r % 2 == 0 else list(reversed(variants))
            for label, python in order:
                samples[label].append(run(python, path, loops))
        base = samples[variants[0][0]]
        med_base = statistics.median(base)
        line = f'{doc:24s} {size:7d} B'
        for label, _ in variants:
            med = statistics.median(samples[label])
            changes = [100.0 * (b - s) / b
                       for b, s in zip(base, samples[label])] if label != variants[0][0] else [0.0]
            wins = sum(1 for c in changes if c > 0)
            line += f'  {label}={med * 1e6:9.1f}us'
            if label != variants[0][0]:
                line += f'({statistics.median(changes):+6.2f}%,{wins}/{len(changes)})'
        print(line, flush=True)


if __name__ == '__main__':
    main()
