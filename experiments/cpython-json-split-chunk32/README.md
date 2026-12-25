# CPython `Modules/_json.c` — portable fixed-chunk reduction (`split-chunk32`)

Minimal, pure ISO C11 patch against CPython `e67114d12f1301e507ca75b86ab199cafaa92c41` (`Modules/_json.c:468–525`).

## Core insight

In our earlier experiments:
- `split-scalar` (monomorphic loops for 1/2/4-byte strings, zero SWAR) beat **even vectorized CPython `main`** on GCC 15.2.0 plain (`+37.41%` ASCII, `+38.52%` Latin-1, `51679738578`), and under Codex's verified full PGO (`51683346085`) beat CPython `main` by **`+15.08%` on `twitter.json`**, **`+3.91%` on `CITM`**, **`+46.34%` on BMP**, **`+57.77%` on wide4**, **`+2.80%` on short fields**, and **`+5.97%` on numbers** — **even though GCC 15 dropped all `ymm`/`zmm` vectorization under PGO**.
- `json-only` (8-byte SWAR for 1-byte strings) dominated long ASCII/Latin-1 (`+76.3%`) under full PGO and on GCC 14, but **lost `−33.5%` / `−37.3%`** when `main` stayed vectorized (GCC 15 plain), and lost to `split-scalar` on `twitter.json` (`+7.62%` vs `+15.08%`), `BMP` (`+30.77%` vs `+46.34%`), and `wide4` (`+34.57%` vs `+57.77%`).

## The `split-chunk32` idea (zero SWAR, zero intrinsics, zero `#ifdef`)

```c
static inline Py_ssize_t
scan_run_1byte(const Py_UCS1 *data, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    const Py_UCS1 lo = strict ? 0x20 : 0x00;
    while (len - next >= 32) {
        Py_UCS1 hit = 0;
        for (int i = 0; i < 32; i++) {
            Py_UCS1 d = data[next + i];
            hit |= (Py_UCS1)((d == '"') | (d == '\\') | (d < lo));
        }
        if (hit) {
            break;
        }
        next += 32;
    }
    for (; next < len; next++) {
        Py_UCS1 d = data[next];
        if (d == '"' || d == '\\' || d < lo) {
            return next;
        }
    }
    return len;
}
```

Why this is special:
1. **No early exit** inside the inner 32-element reduction → GCC 12, GCC 14, GCC 15 (even under full PGO!), and Clang can auto-vectorize all three widths (`Py_UCS1`, `Py_UCS2`, `Py_UCS4`) without relying on fragile early-exit vectorization.
2. **Matching accumulator width** (`Py_UCS1`/`Py_UCS2`/`Py_UCS4`) avoids widening conversions (`vpmovzxbw`/`vpmovzxwd`).
3. **Branchless `d < lo`** (`lo = strict ? 0x20 : 0x00`) handles `strict == 0` and `strict == 1` identically, including `0x00`.
4. **Short strings (`len - end < 32`)** skip the chunk loop in one predicted branch and keep the monomorphic scalar loop.
5. **Local GCC 12.2.0 smoke test** (`-O3 -march=x86-64-v3`, no early-exit vectorizer):
   - 1-byte long (4096 chars): `185.00 ms → 17.08 ms` (**10.83×**, `ymm=13`)
   - 2-byte BMP long (4096 chars): `183.32 ms → 22.93 ms` (**8.00×**, `ymm=21`)
   - 4-byte wide long (4096 chars): `186.92 ms → 33.42 ms` (**5.59×**, `ymm=37`)
   - 1-byte short (12 chars): `251.35 ms → 232.01 ms` (no regression)

## Verification matrix

Tested by `.github/workflows/split-chunk32-matrix.yml` across **GCC 15.2.0** (plain + verified full `test --pgo`), **GCC 14** (plain + verified full `test --pgo`), and **Clang** (plain), with `-Werror=missing-profile -Werror=coverage-mismatch`, identical object paths between generate and use, `test_json`, `parity.py`, and 12-round counterbalanced benchmarks across real (`twitter.json`, `citm_catalog.json`, `canada.json`) and synthetic Unicode corpora.
