"""Measure CPython bytecode sites using identical objects except for type."""
import dis
import random
import sys
import time

class Parent:
    def __init__(self):
        self.x = 1

    def method(self):
        return 1

class A(Parent): pass
class B(Parent): pass
class C(Parent): pass
class D(Parent): pass

def attr(items, loops):
    n = 0
    for _ in range(loops):
        for obj in items:
            n += obj.x
    return n

def method(items, loops):
    n = 0
    for _ in range(loops):
        for obj in items:
            n += obj.method()
    return n

def control(items, loops):
    n = 0
    for _ in range(loops):
        for obj in items:
            n += 1
    return n

def independent(func):
    import types
    return types.FunctionType(func.__code__.replace(), globals())

seed = int(sys.argv[1])
rng = random.Random(seed)
groups = [[cls() for _ in range(256)] for cls in (A,B,C,D)]
cases = {
    'one': [A() for _ in range(1024)],
    'two': [cls() for _ in range(512) for cls in (A, B)],
    'four': [obj for group in zip(*groups) for obj in group],
    'blocked': [obj for group in groups for obj in group],
}
tasks = [(independent(func), name, items) for func in (attr, method, control) for name, items in cases.items()]
for func, name, items in tasks:
    assert func(items, 100) == 102400
print('seed,round,operation,pattern,ns_per_item,opcode')
loops = 500
for r in range(12):
    rng.shuffle(tasks)
    for func, name, items in tasks:
        start = time.process_time_ns()
        n = func(items, loops)
        elapsed = time.process_time_ns() - start
        assert n == loops * len(items)
        op = next((i.opname for i in dis.get_instructions(func, adaptive=True)
                   if i.opname.startswith("LOAD_ATTR")), '-')
        print(seed, r, func.__name__, name, elapsed / n, op, sep=',')
