#!/usr/bin/env python3
"""Verify the accelerated C scanstring against two independent references.

Mode 1 (default): fuzz json.decoder.scanstring (C) against
json.decoder.py_scanstring (pure Python) on the same inputs. Error message
*text* differs between the two implementations by design (the C code quotes
the offending character), so errors are compared by type and position.

Mode 2 (--dump FILE): write a deterministic dump of every outcome so that the
dump of two different builds can be diffed byte for byte. This is the check
that catches a regression introduced by a patch:

    ./python scripts/verify-scanstring.py --dump work/results/base.dump 5000
    ./work/build/json-v2/python scripts/verify-scanstring.py \
        --dump work/results/v2.dump 5000
    cmp work/results/base.dump work/results/v2.dump

Run it inside the interpreter under test: the C scanner is the one that the
patch changes, and json.decoder.py_scanstring is the reference implementation
that ships in the same interpreter.

The comparison against the pure-Python scanner is only meaningful on the
revisions the patches are written for (CPython 3.16, e.g. e67114d): before 3.16
the two implementations legitimately disagree on the reported error position,
for example 0x1f in a value is reported at position 1 by the C scanner and at
position 2 by the Python one. The cross-build dump comparison has no such
caveat.
"""
import json
import json.decoder
import random
import sys

C_SCAN = json.decoder.scanstring
PY_SCAN = json.decoder.py_scanstring

ALPHABET = ['a', 'Z', '0', ' ', '"', '\\', '\x00', '\x01', '\x1f', '\x20',
            '\x7f', '\xe9', '\xff', '\u0100', '\u07ff', '\u0800', '\uffff',
            '\U0001d120', '\n', '\t', '/', 'u']


def outcome(func, doc, end, strict):
    try:
        return ('ok', func(doc, end, strict))
    except Exception as exc:                      # noqa: BLE001 - fuzz harness
        return ('err', type(exc).__name__, getattr(exc, 'pos', None),
                getattr(exc, 'lineno', None), getattr(exc, 'colno', None))


def documents(cases):
    for width in list(range(0, 40)) + [63, 64, 65, 127, 128, 255, 256, 1023]:
        for char in ('a', '\xe9', '\u0100', '\U0001d120'):
            prefix = char * width
            for escape in ('', '\\"', '\\\\', '\\n', '\\u00e9', '\\ud83d\\ude00'):
                docs = [prefix + escape + 'tail',
                        prefix + escape,
                        prefix + '\x1f' + escape + 'tail',
                        prefix + '\\q' + 'tail']
                for body in docs:
                    yield '"' + body + '"'
                    yield '"' + body
                    yield '{"' + body + '": 1}'
                    yield '{"k": "' + body + '"}'
    rng = random.Random(20251225)
    for _ in range(cases):
        body = ''.join(rng.choice(ALPHABET) for _ in range(rng.randrange(0, 60)))
        yield '"' + body + '"'
        yield '"' + body
        yield '["' + body + '", 1]'
        yield '{"' + body + '": "' + body + '"}'


def main():
    if sys.version_info < (3, 16):
        print('note: the pure-Python reference differs from the C scanner before '
              '3.16; compare two builds of the same revision instead')
    dump_path = None
    cases = 5000
    args = sys.argv[1:]
    if args and args[0] == '--dump':
        dump_path = args[1]
        args = args[2:]
    if args:
        cases = int(args[0])

    checked = bad = 0
    lines = []
    for doc in documents(cases):
        for end in (1, 0):
            for strict in (True, False):
                want = outcome(PY_SCAN, doc, end, strict)
                got = outcome(C_SCAN, doc, end, strict)
                checked += 1
                if want != got:
                    bad += 1
                    if bad <= 5:
                        print('MISMATCH', repr(doc)[:70], end, strict)
                        print('  pure:', want)
                        print('  c   :', got)
                if dump_path is not None:
                    lines.append(repr((doc, end, strict, got)))
    print(f'scanstring: {checked} comparisons against pure-Python, {bad} mismatches')
    if dump_path is not None:
        with open(dump_path, 'w', encoding='utf-8') as f:
            f.write('\n'.join(lines))
        print(f'dumped {len(lines)} outcomes to {dump_path}')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
