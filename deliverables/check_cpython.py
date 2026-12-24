#!/usr/bin/env python3
"""Compare JSON values and exception details on both sides of word boundaries."""

import argparse
import itertools
import json
from pathlib import Path
import random
import subprocess
import sys


def cases():
    tails = ['"', '\\"x"', '\\\\x"', '\\u00e9x"', '\\ud834\\udd20x"',
             '\\uZZZZx"', '\\q"', '', '\\', '\\u001', '\r"', '\0"', '\x1f"',
             'é"', 'ż"', '🐍"']
    for size, char, tail, strict in itertools.product(
            range(96), ['a', 'é'], tails, [True, False]):
        yield '"' + char * size + tail, strict
        yield '{"' + char * size + tail + ':1}', strict
    rng = random.Random(1933)
    alphabet = 'abcdefq"\\\x01\x1f\r\n\x80\xffą🐍'
    for _ in range(5000):
        length = rng.randrange(180)
        text = 'a' * length + ''.join(rng.choices(alphabet, k=rng.randrange(12)))
        yield '"' + text + rng.choice(tails), rng.choice([True, False])


def run_worker():
    for payload, strict in json.load(sys.stdin):
        try:
            result = ['value', json.loads(payload, strict=strict)]
        except json.JSONDecodeError as error:
            result = ['error', type(error).__name__, error.msg, error.pos,
                      error.lineno, error.colno]
        print(json.dumps(result, ensure_ascii=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline')
    parser.add_argument('candidate')
    args = parser.parse_args()
    corpus = list(cases())
    encoded = json.dumps(corpus)
    results = [subprocess.run([python, str(Path(__file__).resolve()), '--worker'],
                              input=encoded, text=True, capture_output=True,
                              check=True).stdout.splitlines()
               for python in (args.baseline, args.candidate)]
    for case, before, after in zip(corpus, *results, strict=True):
        if before != after:
            raise AssertionError((case, before, after))
    print(f'{len(corpus)} JSON value and error comparisons passed')


if __name__ == '__main__':
    if sys.argv[1:] == ['--worker']:
        run_worker()
    else:
        main()
