"""Parity check comparing two compiled CPython _json extension modules."""
import importlib.util
import sys


def load_module(path: str, name: str):
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load module from {path}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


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


def run_case(mod, doc: str, idx: int, strict: int):
    try:
        return ("ok", mod.scanstring(doc, idx, strict))
    except Exception as exc:
        return ("err", type(exc).__name__, getattr(exc, "pos", None), str(exc))


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit("usage: parity.py <base_json.so> <cand_json.so>")
    base_so, cand_so = sys.argv[1], sys.argv[2]
    m1 = load_module(base_so, "_j_base")
    m2 = load_module(cand_so, "_j_cand")
    cases = build_cases()
    for doc, idx, strict in cases:
        r1 = run_case(m1, doc, idx, strict)
        r2 = run_case(m2, doc, idx, strict)
        if r1 != r2:
            raise SystemExit(
                f"MISMATCH on {doc!r} idx={idx} strict={strict}: {r1!r} vs {r2!r}"
            )
    print(f"parity OK ({len(cases)} cases): {base_so.split('/')[-1]} vs {cand_so.split('/')[-1]}")


if __name__ == "__main__":
    main()
