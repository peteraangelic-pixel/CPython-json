"""Count CPython LOAD_ATTR specialization outcomes after workload warmup."""
import json
import runpy
import sys
from _opcode import get_specialization_stats
from pathlib import Path


class Parent:
    def __init__(self):
        self.x = 1


class A(Parent):
    pass


class B(Parent):
    pass


class C(Parent):
    pass


class D(Parent):
    pass


def read_attributes(items, loops):
    total = 0
    for _ in range(loops):
        for obj in items:
            total += obj.x
    assert total == len(items) * loops


def prepare(case, benchmarks):
    if case in {"one", "two", "four", "grouped"}:
        classes = {"one": (A,), "two": (A, B)}.get(case, (A, B, C, D))
        if case == "grouped":
            items = [cls() for cls in classes for _ in range(1024 // len(classes))]
        else:
            items = [classes[i % len(classes)]() for i in range(1024)]
        return lambda: read_attributes(items, 250)

    benchmark = runpy.run_path(benchmarks / f"bm_{case}" / "run_benchmark.py")
    if case in {"richards", "richards_super"}:
        return lambda: benchmark["Richards"]().run(2)
    if case == "comprehensions":
        return lambda: benchmark["bench_comprehensions"](1000)
    if case == "deltablue":
        return lambda: [benchmark["delta_blue"](100) for _ in range(20)]
    raise ValueError(f"unknown benchmark {case}")


def main():
    case = sys.argv[1]
    workload = prepare(case, Path(sys.argv[2]))
    expected = workload()
    sys._stats_on()
    sys._stats_clear()
    result = workload()
    sys._stats_off()
    stats = get_specialization_stats()["load_attr"]
    if case in {"richards", "richards_super"}:
        assert result is True and expected is True
    print(json.dumps({"case": case, **stats}, sort_keys=True))


if __name__ == "__main__":
    main()
