# CPython `Modules/_json.c` — zero-SWAR `split-scalar` experiment

Minimal, pure ISO C patch against CPython `e67114d12f1301e507ca75b86ab199cafaa92c41` (`Modules/_json.c:471–520`).

## Hypothesis

In `scanstring_unicode()`, the hot loop calls `PyUnicode_READ(kind, buf, next)` on every iteration and embeds `raise_errmsg(...)` + `goto bail;` inside the loop body. Under GCC 15.2.0 (`-march=x86-64-v3`):

1. **Without PGO** (`experiments/gcc-pgo-repro`, runs `51678288266`, `51678473644`, `51678674272`), GCC 15 emits **109** `ymm`/`zmm` instructions for the shared loop vs **18–20** for monomorphic loops, and splitting the loop alone (`split_scalar`, **zero SWAR/SIMD**) is **2.6–3.0× faster** on long 1-byte strings and **1.5–1.7× faster** on long 2-byte BMP strings.
2. **With PGO** (Codex `results/actions/51612845344`), GCC 15 fails to vectorize the shared loop (`Modules/_json.c:505:35: missed: not vectorized: unsupported control flow in loop.`), causing a **3.5–6.2×** slowdown on long strings.

## Change (`split-scalar.patch`)

- Adds three `static inline` monomorphic helpers: `scan_run_1byte`, `scan_run_2byte`, `scan_run_4byte`.
- Each helper checks `d == '"' || d == '\\' || (d <= 0x1f && strict)` and returns `next` (or `len`).
- Moves `raise_errmsg("Invalid control character at", ...)` and `goto bail;` **outside** the hot loops.
- Zero SWAR bit-tricks, zero intrinsics, zero endianness assumptions, zero `scanstring_unicode()` signature changes.

## Trade-off to watch

On non-vectorizing compilers (e.g. GCC 14.3, `0` `ymm`/`zmm` instructions in `51678674272`), `split_scalar` alone is flat (~0%) on long strings, while `deliverables/cpython-json.patch` (8-byte SWAR) wins **+67%** on long 1-byte strings. This experiment tests how `split-scalar` compares against both `main` and `json-only` directly inside real CPython `Modules/_json.so` under GCC 15.2.0 plain and PGO.

## Verification

Tested by `.github/workflows/split-scalar-cpython.yml` (isolated `Modules/_json.so` matrix under matched GCC 15.2.0 flags, both plain `-O3` and `-fprofile-use`, plus `test_json` and `cpython-json-lab check`/`paired`). Also registered as variant `split-scalar` in `scripts/build-cpython.sh`.
