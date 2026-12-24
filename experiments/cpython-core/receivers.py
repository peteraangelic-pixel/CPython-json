"""Count receiver types independently of any timing."""
import collections
import runpy
import sys

for name in ['richards', 'richards_super']:
    m = runpy.run_path(f'{sys.argv[1]}/bm_{name}/run_benchmark.py')
    for method in ('isTaskHoldingOrWaiting', 'runTask'):
        calls = []
        def profile(frame, event, arg):
            if event == 'call' and frame.f_code.co_name == method and frame.f_back.f_code.co_name == 'schedule':
                calls.append(type(frame.f_locals['self']).__name__)
        sys.setprofile(profile)
        ok = m['Richards']().run(1)
        sys.setprofile(None)
        assert ok and calls
        print(name,method,len(calls),dict(collections.Counter(calls)))
        for size in (1,2,3,4):
            cache = []
            misses = 0
            for typ in calls:
                if typ in cache:
                    cache.remove(typ)
                else:
                    misses += 1
                cache.insert(0,typ)
                del cache[size:]
            print('  simulated LRU',size,'misses',misses,f'({misses/len(calls):.2%})')
