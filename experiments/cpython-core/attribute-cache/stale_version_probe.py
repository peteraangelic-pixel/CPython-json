"""Inspect a cached type version that became stale before promotion."""
import dis
import sys
from _testcapi import type_get_version

class A:
    pass

class B:
    pass

a, b = A(), B()
a.x, b.x = 1, 2


def read(obj):
    return obj.x


def report(label):
    instruction = next(ins for ins in dis.get_instructions(read, adaptive=True)
                       if ins.opname.startswith("LOAD_ATTR"))
    opcode = instruction.opname
    first = int.from_bytes(instruction.cache_info[1][2], sys.byteorder)
    second = (int.from_bytes(instruction.cache_info[2][2], sys.byteorder)
              if opcode == "LOAD_ATTR_INSTANCE_VALUE_TWO_TYPES" else "-")
    print(label, opcode, type_get_version(A), type_get_version(B), first, second)


print("phase opcode A_version B_version cached_first cached_second")
for _ in range(256):
    assert read(a) == 1
report("A_warmed")
A.marker = True
report("A_changed")
for _ in range(256):
    assert read(b) == 2
report("B_warmed")
A.x = property(lambda self: 3)
assert read(a) == 3
assert read(b) == 2
del A.x
for _ in range(4096):
    assert read(a) == 1
    assert read(b) == 2
report("A_and_B_rewarmed")
