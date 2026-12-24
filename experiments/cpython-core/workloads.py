"""Run CPU-bound workloads from pyperformance, plus a kwargs stress case."""
import runpy
import sys
import time

case, source, duration = sys.argv[1:]
if case == 'kwargs':
    left = {f'left{i}': i for i in range(32)}
    right = {f'right{i}': i for i in range(32)}

    def target(**kw):
        return len(kw)

    def repeat():
        for _ in range(500):
            assert target(**left, **right) == 64
else:
    module = runpy.run_path(f'{source}/bm_{case}/run_benchmark.py')
    if case == 'comprehensions':
        def repeat():
            module['bench_comprehensions'](100)
    elif case == 'richards':
        engine = module['Richards']()
        def repeat():
            assert engine.run(1)
    elif case == 'nbody':
        def repeat():
            module['bench_nbody'](1, 'sun', 1000)
    else:
        raise ValueError(case)

start = time.process_time()
count = 0
while time.process_time() - start < float(duration):
    repeat()
    count += 1
print(case, count, f'{time.process_time() - start:.3f}s CPU')
