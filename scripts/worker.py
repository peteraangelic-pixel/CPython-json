"""Operations that must run inside the interpreter under test."""
import json
import sys
import time


def check():
    for payload, strict in json.load(sys.stdin):
        try:
            result = ['value', json.loads(payload, strict=strict)]
        except json.JSONDecodeError as error:
            result = ['error', type(error).__name__, error.msg, error.pos,
                      error.lineno, error.colno]
        print(json.dumps(result, ensure_ascii=True))


def measure(decode, document):
    expected = decode(document)
    # Warm up caches and branch predictors before starting the timed loop.
    decode(document)
    start = time.perf_counter()
    iterations = 0
    while True:
        for _ in range(24):
            decode(document)
        iterations += 24
        elapsed = time.perf_counter() - start
        if elapsed >= 0.075:
            break
    if decode(document) != expected:
        raise ValueError('inconsistent decoding')
    return elapsed / iterations


def decoder(path):
    import importlib.util
    spec = importlib.util.spec_from_file_location('_json', path)
    if spec is None or spec.loader is None:
        raise RuntimeError(f'unable to load extension module from {path}')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    original = json.scanner.make_scanner
    try:
        json.scanner.make_scanner = module.make_scanner
        return json.JSONDecoder()
    finally:
        json.scanner.make_scanner = original


def paired(document, paths):
    first, second = map(decoder, paths)
    if type(first.scan_once) is type(second.scan_once):
        raise RuntimeError('both modules use the same scanner')
    if first.decode(document) != second.decode(document):
        raise ValueError('different decoder results')
    for engine in first, second:
        measure(engine.decode, document)
    print(json.dumps([measure(engine.decode, document) for engine in (first, second)]))


def missing():
    from importlib.machinery import FileFinder, SourceFileLoader, SourcelessFileLoader
    import os
    finder = FileFinder(os.path.dirname(__file__), (SourceFileLoader, ['.py']),
                        (SourcelessFileLoader, ['.pyc']))
    name = '_benchmark_missing_module'
    if finder.find_spec(name) is not None:
        raise RuntimeError('expected a cache miss')
    # Warm up before timing and run long enough to dampen timer jitter on fast CPUs.
    for _ in range(1_000):
        finder.find_spec(name)
    start = time.perf_counter()
    iterations = 0
    while True:
        for _ in range(500):
            finder.find_spec(name)
        iterations += 500
        elapsed = time.perf_counter() - start
        if elapsed >= 0.075:
            break
    print(elapsed / iterations)


if __name__ == '__main__':
    mode = sys.argv[1]
    if mode == 'check':
        check()
    elif mode == 'missing':
        missing()
    elif mode == 'loads':
        print(measure(json.loads, sys.stdin.buffer.read().decode('utf-8')))
    elif mode == 'paired':
        paired(sys.stdin.buffer.read().decode('utf-8'), sys.argv[2:])
    else:
        raise ValueError(mode)
