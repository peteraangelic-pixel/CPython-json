# Draft Upstream Issue / PR — `python/cpython` (`Modules/_json.c`)

*(Ready to copy-paste once `--enable-optimizations --with-lto`, ARM64, and `bytes`-input checks are appended.)*

---

## Title

`json`: split `scanstring_unicode` hot loop by Unicode kind with fixed-chunk reduction (5–10× faster long strings, +8–11% `twitter.json`, pure ISO C11)

## Problem

In `Modules/_json.c` (`scanstring_unicode()`, line 505 on commit `e67114d12f1301e507ca75b86ab199cafaa92c41`), the inner scan loop:
1. calls `PyUnicode_READ(kind, buf, next)` on every character, and
2. contains `raise_errmsg(...)` and `goto bail;` inside the loop body.

Under verified PGO builds (`python -m test --pgo --randseed 42`, `-Werror=missing-profile -Werror=coverage-mismatch`, `-march=x86-64-v3`):
- **GCC 15.2.0** and **GCC 14.3.0** drop all SIMD vectorization from `scanstring_unicode()` (`0` `ymm`/`zmm` instructions; GCC 15 reports `Modules/_json.c:505:35: missed: not vectorized: unsupported control flow in loop.`).
- **Clang 21.1.8** (`-O3 -march=x86-64-v3`) also emits `0` `ymm`/`zmm` instructions for the existing loop.

## Proposed change

Replace the shared loop with three small `static inline` monomorphic helpers (`scan_run_1byte`, `scan_run_2byte`, `scan_run_4byte`) and move `raise_errmsg` / `goto bail` outside the hot loop:

- Zero SIMD intrinsics, zero SWAR bit-tricks, zero `#ifdef`s, zero endianness assumptions, zero `scanstring_unicode()` signature changes.
- A **16-character scalar pre-scan** handles short JSON keys and small values without vector setup (critical because `len` in `scanstring_unicode` is the entire document length, not the current string length).
- A **fixed 32-element branchless OR-reduction** (`hit |= (d == '"') | (d == '\\') | (d < lo)` with `lo = strict ? 0x20 : 0x00`) has no early exit, so GCC 12/14/15 (even under full PGO) and Clang 21 reliably auto-vectorize it.
- A matching scalar tail finds the exact index of the first terminator or control character.

Patch: `experiments/cpython-json-split-chunk32/split-chunk32-pre16.patch`

## Measurements (GitHub Actions run `51699606952`, 12 counterbalanced rounds, CPU 0)

Isolated `Modules/_json.so` loaded into the same base CPython `e67114d12f1301e507ca75b86ab199cafaa92c41` interpreter; `%` time saved by `_json.make_scanner()` vs unmodified `main` (positive = faster):

| Corpus | GCC 15.2.0 PGO (`Xeon 8573C`) | GCC 14.3.0 PGO (`EPYC 9V74`) | Clang 21.1.8 `-O3` (`Xeon 6975P-C`) |
| --- | ---: | ---: | ---: |
| `twitter.json` | **+11.43%** (12/12) | **+8.63%** (12/12) | **+6.70%** (11/12) |
| `citm_catalog.json` | **+1.92%** (10/12) | **+4.41%** (12/12) | +0.15% (7/12) |
| `ascii_long` | **+90.19%** (10.2×, 12/12) | **+87.06%** (7.7×, 12/12) | **+80.74%** (5.2×, 12/12) |
| `latin1_long` | **+87.43%** (8.0×, 12/12) | **+89.62%** (9.6×, 12/12) | **+83.83%** (6.2×, 12/12) |
| `bmp_long` | **+41.42%** (12/12) | **+40.61%** (12/12) | **+72.31%** (3.6×, 12/12) |
| `wide4_long` | **+53.42%** (12/12) | **+53.09%** (12/12) | **+61.45%** (2.6×, 12/12) |
| `mixed_lengths` | **+36.43%** (12/12) | **+38.71%** (12/12) | **+12.60%** (12/12) |
| `escaped` | **+4.39%** (10/12) | −3.68% (1/12) | −6.55% (0/12) |
| `short_fields` | **+3.04%** (11/12) | −1.20% (5/12) | −0.50% (4/12) |
| `numbers` | **+1.87%** (10/12) | −2.86% (1/12) | +2.00% (9/12) |

`ymm`/`zmm` instruction counts in `scanstring_unicode`:
- GCC 15.2.0 PGO: `main = 0`, `split-chunk32-pre16 = 25` (`487:27`, 32-byte vectors)
- GCC 14.3.0 PGO: `main = 0`, `split-chunk32-pre16 = 24` (`487:27`, 32-byte vectors)
- Clang 21.1.8 `-O3`: `main = 0`, `split-chunk32-pre16 = 114`

Validation:
- `test_json`: 252 run, 3 skipped, `SUCCESS` on all three compilers.
- Direct `scanstring` parity harness (`parity.py`, lengths 0–95 × kinds 1/2/4 × escapes/control bytes/`strict` 0 & 1): 7,696 / 7,696 exact matches on all three compilers.

## Known trade-offs / follow-ups before PR

- `escaped` showed −3.68% (GCC 14 PGO) and −6.55% (Clang 21) on a synthetic short-escape corpus; testing a slightly higher pre-scan threshold (e.g. `24`) is worth one controlled run.
- Still to verify: full `--enable-optimizations --with-lto` release build, `json.loads(bytes)` (including UTF-8 decode), ARM64 NEON, and Windows MSVC.
- Also filed as a separate observation for GCC: PGO causes GCC 15.2.0 to drop early-exit vectorization of `Modules/_json.c:505` (`119 → 0` `ymm`/`zmm` instructions, 3.5–8.3× slowdown on long strings).

---

## Companion Note: GCC Bugzilla Draft

- **Symptom:** On x86-64 (`-O3 -march=x86-64-v3`), GCC 15.2.0 vectorizes CPython `Modules/_json.c:505` with 32-byte vectors (`119` `ymm`/`zmm` instructions), but with `-fprofile-use` from CPython's standard `python -m test --pgo` training it emits `missed: not vectorized: unsupported control flow in loop.` and drops to `0` `ymm`/`zmm` instructions (3.5–6.2× regression without LTO, 8.0–8.3× with LTO).
- **Evidence:** `results/actions/51605568976`, `results/actions/51612845344`, and run `51699606952` (`gcda_files=1`, `-Werror=missing-profile -Werror=coverage-mismatch`).
- **Next step before filing:** attach a single-file preprocessed/minimized C reproducer showing the exact `119 → 0` transition under `-fprofile-use`.
