"""Measure one warmed workload in the interpreter under test."""
import dis
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "pystats"))
from attribute_stats import prepare, read_attributes

case = sys.argv[1]
workload = prepare(case, Path(sys.argv[2]))
for _ in range(2):
    if workload() is False:
        raise RuntimeError(f"{case} failed during warmup")

iterations = 0
start = time.process_time_ns()
while True:
    if workload() is False:
        raise RuntimeError(f"{case} failed")
    iterations += 1
    elapsed = time.process_time_ns() - start
    if elapsed >= 100_000_000:
        break

opcode = "-"
if case in {"one", "two", "four", "grouped"}:
    opcode = next(
        i.opname for i in dis.get_instructions(read_attributes, adaptive=True)
        if i.opname.startswith("LOAD_ATTR")
    )
print(elapsed / iterations, opcode)
