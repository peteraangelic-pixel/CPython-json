import dis
import runpy
import sys
for case, names, expr in [('float',['Point.normalize'],'benchmark(10000)'),
                          ('spectral_norm',['eval_A'],'bench_spectral_norm(1)'),
                          ('richards',['schedule','Task.runTask','TaskState.isTaskHoldingOrWaiting'],'Richards().run(2)'),
                          ('nbody',['advance'],"bench_nbody(1,'sun',1000)")]:
    m=runpy.run_path(f'{sys.argv[1]}/bm_{case}/run_benchmark.py')
    eval(expr, m)
    for name in names:
        print(case, name)
        for i in dis.get_instructions(eval(name,m),adaptive=True):
            if i.opname.startswith(("BINARY_OP","LOAD_ATTR","CALL")):
                print(f"{i.offset} {i.opname} {i.argrepr}".rstrip())
