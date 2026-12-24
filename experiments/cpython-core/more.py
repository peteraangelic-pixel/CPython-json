"""Execute pyperformance workload functions for native statistical profiling."""
import runpy
import sys
import time

case, source, duration = sys.argv[1:]
m = runpy.run_path(f'{source}/bm_{case}/run_benchmark.py')
repeat = {
    'deltablue': lambda: m['delta_blue'](100),
    'float': lambda: m['benchmark'](m['POINTS']),
    'raytrace': lambda: m['bench_raytrace'](1, m['DEFAULT_WIDTH'], m['DEFAULT_HEIGHT'], None),
    'spectral_norm': lambda: m['bench_spectral_norm'](1),
    'deepcopy': lambda: m['benchmark'](20),
    'go': lambda: m['versus_cpu'](),
    'generators': lambda: m['bench_generators'](10),
    'richards_super': lambda: m['Richards']().run(1),
}[case]
start = time.process_time()
count = 0
while time.process_time() - start < float(duration):
    repeat()
    count += 1
print(case, count, f'{time.process_time() - start:.3f}s CPU')
