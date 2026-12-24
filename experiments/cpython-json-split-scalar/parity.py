"""Parity check comparing two compiled CPython _json extension modules."""
import importlib.util
import json
import subprocess
import sys


def build_cases():
    cases = []
    for n in range(0, 96):
        for ch in ("a", "é", "ą", "😀"):
            s = ch * n
            for esc in ("", r'\"', r"\\", r"\u00e9", r"\n"):
                cases.append(('"' + s + esc + 'tail"', 1, 1))
                cases.append(('"' + s + "\x1f" + 'tail"', 1, 1))
                cases.append(('"' + s + "\x1f" + 'tail"', 1, 0))
                cases.append(('"' + s, 1, 1))
    # Explicit boundary cases around empty tail, index 0, and control byte 0x00.
    for s in ("", "\x00", "a\x00b", "é\x00b", "ą\x00b", "😀\x00b", '\\"', "\\\\"):
        cases.append(('"' + s + '"', 1, 1))
        cases.append(('"' + s + '"', 1, 0))
    return cases


def worker(path: str) -> None:
    spec = importlib.util.spec_from_file_location("_json", path)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load _json module from {path}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    cases = json.load(sys.stdin)
    out = []
    for doc, idx, strict in cases:
        try:
            out.append(["ok", mod.scanstring(doc, idx, strict)])
        except Exception as exc:
            out.append(["err", type(exc).__name__, getattr(exc, "pos", None), str(exc)])
    json.dump(out, sys.stdout)


def run_child(path: str, payload: bytes):
    proc = subprocess.run(
        [sys.executable, __file__, "--worker", path],
        input=payload,
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(
            f"worker failed for {path}: {proc.stderr.decode(errors='replace').strip()}"
        )
    return json.loads(proc.stdout)


def main() -> None:
    if len(sys.argv) == 3 and sys.argv[1] == "--worker":
        worker(sys.argv[2])
        return
    if len(sys.argv) != 3:
        raise SystemExit("usage: parity.py <base_json.so> <cand_json.so>")
    base_so, cand_so = sys.argv[1], sys.argv[2]
    cases = build_cases()
    payload = json.dumps(cases).encode()
    r1 = run_child(base_so, payload)
    r2 = run_child(cand_so, payload)
    if len(r1) != len(cases) or len(r2) != len(cases):
        raise SystemExit("worker response length does not match the corpus")
    for (doc, idx, strict), a, b in zip(cases, r1, r2):
        if a != b:
            raise SystemExit(
                f"MISMATCH on {doc!r} idx={idx} strict={strict}: {a!r} vs {b!r}"
            )
    print(f"parity OK ({len(cases)} cases): {base_so.split('/')[-1]} vs {cand_so.split('/')[-1]}")


if __name__ == "__main__":
    main()
