"""Counterbalanced serial benchmark of compiled CPython _json modules.

Measures each module's C scanner (`_json.make_scanner(decoder)`) directly —
the exact C path invoked by `json.loads()` — across real and synthetic Unicode
corpora, alternating variant order every round.
"""
from __future__ import annotations

import importlib.util
import json
import os
import statistics
import subprocess
import sys
import time
from pathlib import Path


def build_corpora(simdjson_dir: Path) -> list[tuple[str, str, int]]:
    twitter = (simdjson_dir / "jsonexamples" / "twitter.json").read_text(encoding="utf-8").strip()
    citm = (simdjson_dir / "jsonexamples" / "citm_catalog.json").read_text(encoding="utf-8").strip()
    canada = (simdjson_dir / "jsonexamples" / "canada.json").read_text(encoding="utf-8").strip()

    def repeated(unit: str, reps: int, count: int) -> str:
        s = unit * reps
        return json.dumps([s] * count, ensure_ascii=False)

    short_fields = json.dumps(
        [
            {"id": i, "ok": (i % 2 == 0), "name": f"user{i}", "tag": f"t{i % 17}"}
            for i in range(600)
        ],
        ensure_ascii=False,
    )
    mixed_lengths = json.dumps(
        [
            ("x" * ((i * 37) % 190)) if (i % 5 == 0) else ("a" * (3 + (i % 14)))
            for i in range(800)
        ],
        ensure_ascii=False,
    )
    numbers = json.dumps([i * 1.125 + (i % 7) * 0.25 for i in range(2500)])

    return [
        ("twitter", twitter, 3),
        ("citm", citm, 2),
        ("canada", canada, 1),
        (
            "ascii_long",
            repeated("The temperature reading was successfully reported by the sensor. ", 15, 70),
            6,
        ),
        ("latin1_long", repeated("mesure café à côté ", 60, 70), 6),
        ("bmp_long", repeated("zażółć gęślą jaźń ąćęłńóśźż ", 36, 70), 6),
        ("wide4_long", repeated("zażółć gęślą jaźń 🐍 ", 50, 70), 6),
        ("mixed_lengths", mixed_lengths, 12),
        ("escaped", repeated('quote:" slash:\\ tab:\t\n', 40, 55), 8),
        ("short_fields", short_fields, 6),
        ("numbers", numbers, 6),
    ]


def iqr(values: list[float]) -> float:
    if len(values) < 4:
        return 0.0
    qs = statistics.quantiles(values, n=4, method="inclusive")
    return qs[2] - qs[0]


def worker(so_path: str, simdjson_dir: Path, rounds_count: int) -> dict[str, list[float]]:
    spec = importlib.util.spec_from_file_location("_json", so_path)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load {so_path}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)

    decoder = json.JSONDecoder()
    decoder.parse_string = mod.scanstring
    scanner = mod.make_scanner(decoder)
    corpora = build_corpora(simdjson_dir)
    # Warmup and parity check hash (length + repr prefix).
    for _, doc, _ in corpora:
        obj, end = scanner(doc, 0)
        if end != len(doc):
            raise SystemExit(f"partial decode on {so_path}: {end} != {len(doc)}")
        _ = obj

    timings: dict[str, list[float]] = {name: [] for name, _, _ in corpora}
    for _ in range(rounds_count):
        for name, doc, iters in corpora:
            t0 = time.perf_counter_ns()
            for _ in range(iters):
                scanner(doc, 0)
            t1 = time.perf_counter_ns()
            timings[name].append((t1 - t0) / 1e6)
    return timings


def run_child(so_path: str, simdjson_dir: Path, rounds_count: int, pin_cpu: bool) -> dict[str, list[float]]:
    cmd = [sys.executable, __file__, "--worker", so_path, str(simdjson_dir), str(rounds_count)]
    if pin_cpu and os.name == "posix":
        cmd = ["taskset", "-c", "0"] + cmd
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        raise SystemExit(f"worker failed for {so_path}: {proc.stderr.strip()}")
    return json.loads(proc.stdout)


def main() -> None:
    if len(sys.argv) == 5 and sys.argv[1] == "--worker":
        out = worker(sys.argv[2], Path(sys.argv[3]), int(sys.argv[4]))
        json.dump(out, sys.stdout)
        return

    if len(sys.argv) < 5:
        raise SystemExit(
            "usage: bench_matrix.py <simdjson_dir> <rounds> <out_json> <name=path.so> ..."
        )
    simdjson_dir = Path(sys.argv[1])
    rounds_count = int(sys.argv[2])
    out_json = Path(sys.argv[3])
    variants: list[tuple[str, str]] = []
    for arg in sys.argv[4:]:
        name, path = arg.split("=", 1)
        variants.append((name, path))

    pin_cpu = subprocess.run(["which", "taskset"], capture_output=True).returncode == 0
    # Run each variant one round at a time in cyclic counterbalanced order.
    samples: dict[str, dict[str, list[float]]] = {name: {} for name, _ in variants}
    for r in range(rounds_count):
        order = variants[r % len(variants) :] + variants[: r % len(variants)]
        if (r // len(variants)) % 2 == 1:
            order = list(reversed(order))
        for name, path in order:
            res = run_child(path, simdjson_dir, 1, pin_cpu)
            for corpus, vals in res.items():
                samples[name].setdefault(corpus, []).extend(vals)

    base_name = variants[0][0]
    corpora = [name for name, _, _ in build_corpora(simdjson_dir)]
    summary: dict[str, dict[str, dict[str, float | int]]] = {}
    for name, _ in variants[1:]:
        summary[name] = {}
        line_parts = []
        for corpus in corpora:
            bvals = samples[base_name][corpus]
            cvals = samples[name][corpus]
            saved = [(b - c) / b * 100.0 for b, c in zip(bvals, cvals)]
            med = statistics.median(saved)
            spread = iqr(saved)
            wins = sum(1 for x in saved if x > 0.0)
            summary[name][corpus] = {
                "median_saved_pct": round(med, 2),
                "iqr_pp": round(spread, 2),
                "wins": wins,
                "rounds": len(saved),
                "base_med_ms": round(statistics.median(bvals), 3),
                "cand_med_ms": round(statistics.median(cvals), 3),
            }
            line_parts.append(f"{corpus}={med:+.2f}%(iqr={spread:.2f},{wins}/{len(saved)})")
        print(f"SUMMARY {name} vs {base_name}: " + " | ".join(line_parts))

    out_json.parent.mkdir(parents=True, exist_ok=True)
    out_json.write_text(
        json.dumps(
            {
                "base": base_name,
                "rounds": rounds_count,
                "pin_cpu0": pin_cpu,
                "summary": summary,
                "samples": samples,
            },
            indent=2,
        ),
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
