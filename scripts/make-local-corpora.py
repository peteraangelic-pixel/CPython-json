#!/usr/bin/env python3
"""Generate the JSON corpora used by the local verification of the JSON scanner.

The shapes mirror scripts/worker.py and src/data.rs so the numbers can be put
next to the Actions results, but the documents are regenerated deterministically
here: no network access and no twitter.json download is needed.

    python3 scripts/make-local-corpora.py work/corpora
    python3 scripts/bench-loads.py work/corpora 9 \
        base=work/build/main/python v2=work/build/json-v2/python

Sizes and the SHA-256 of every document are printed so a run can be tied back
to results/local/2026-12-25/environment.txt.
"""
import json
import os
import random

import hashlib
import sys

OUT = sys.argv[1] if len(sys.argv) > 1 else 'work/corpora'
rng = random.Random(20251225)


def dump(name, text):
    path = os.path.join(OUT, name)
    with open(path, 'w', encoding='utf-8') as f:
        f.write(text)
    with open(path, 'rb') as f:
        digest = hashlib.sha256(f.read()).hexdigest()
    print(f'{name:24s} {os.path.getsize(path):8d} B  {digest}')


def main():
    os.makedirs(OUT, exist_ok=True)

    # one long 1-byte value: the case the PGO build regressed 4x on
    dump('ascii_text.json', json.dumps({'text': 'a' * 80000}, ensure_ascii=True))
    dump('latin1_text.json', json.dumps({'text': '\xe9' * 50000}, ensure_ascii=False))
    dump('wide_text.json', json.dumps({'text': '\U0001d11e' * 20000}, ensure_ascii=False))

    # many escapes: the chunk after the first escape is the interesting part
    dump('escaped_text.json', json.dumps(
        {'text': 'abc\\n def\\t ' * 5000}, ensure_ascii=True))

    # many short fields, the corpus that regressed 3.7% with patch v1
    rows = [{'id': i, 'name': 'sensor%03d' % (i % 200), 'region': 'eu-west-1',
             'unit': 'ms', 'ok': bool(i % 3)} for i in range(2000)]
    dump('short_fields.json', json.dumps(rows, ensure_ascii=True))

    # numbers only
    dump('numbers.json', json.dumps([i * 1.5 for i in range(8000)] +
                                    list(range(8000)) * 1, ensure_ascii=True))

    # mixed value lengths 0..256
    values = ['x' * rng.randrange(0, 257) for _ in range(1500)]
    dump('mixed_lengths.json', json.dumps(values, ensure_ascii=True))

    # long object keys: keys are a large share of scanned strings
    keys = {'k%04d' % i + 'z' * 120: i for i in range(600)}
    dump('long_keys.json', json.dumps(keys, ensure_ascii=True))

    # tiny document, startup-ish
    dump('small.json', json.dumps({'a': [1, 2, 3] * 20}, ensure_ascii=True))


if __name__ == '__main__':
    main()
