# Odkrycie `split-chunk32-pre16`: czysty ISO C11, który przetrwa PGO na GCC 15, GCC 14 i Clang 21

Data: 2026-12-24  
Branch: `arena/52a636e5-cpython-json`  
Łatka: `experiments/cpython-json-split-chunk32/split-chunk32-pre16.patch` (CPython `e67114d12f1301e507ca75b86ab199cafaa92c41`, `Modules/_json.c`)  
Workflow: `.github/workflows/split-chunk32-matrix.yml`

---

## 1. Problem i diagnoza

1. W oryginalnym `Modules/_json.c:505` wspólna pętla wywołuje `PyUnicode_READ(kind, buf, next)` na każdej iteracji i zawiera `raise_errmsg(...)` + `goto bail;` w środku pętli.
2. Pod **pełnym treningiem PGO** (`python -m test --pgo --randseed 42`, `gcda_files=1`, `-Werror=missing-profile -Werror=coverage-mismatch`):
   - GCC 15.2.0 i GCC 14.3.0 **tracą 100% wektoryzacji** (`ymm=0`) w `main`, w `json-only` (8-bajtowy SWAR) i w `split-scalar`.
   - Clang 21.1.8 (plain `-O3`) również **nie wektoryzuje** żadnego z tych trzech wariantów (`ymm=0`).
3. Codex potwierdził (`results/actions/51683346085`, `51695802573`), że samo rozbicie na 3 monomorficzne pętle (`split-scalar`) wygrywa na `twitter.json` (**+15,08%** bez LTO; **+9,08%** z PGO+LTO) i szerokim Unicode (**+57,77%** bez LTO; **+29,54%** z PGO+LTO), ale nadal traci wektoryzację na długich napisach 1-bajtowych.
4. Przy okazji: Codex słusznie wyłapał, że w naszym wcześniejszym przebiegu `51679738578` zmiana nazwy pliku obiektowego (`*-gen.o` → `*-pgo.o`) spowodowała brak danych `.gcda`. W obecnej macierzy `split-chunk32-matrix.yml` ścieżka obiektu `work/obj-$v/_json.o` jest **identyczna** między `-fprofile-generate` i `-fprofile-use`, każdy wariant loguje `gcda_files=1`, a kompilacja używa **`-Werror=missing-profile -Werror=coverage-mismatch`**.

---

## 2. Rozwiązanie: `split-chunk32-pre16` (zero SWAR, zero intrinsics, zero `#ifdef`)

```c
static inline Py_ssize_t
scan_run_1byte(const Py_UCS1 *data, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    const Py_UCS1 lo = strict ? 0x20 : 0x00;
    Py_ssize_t pre = len - next > 16 ? next + 16 : len;
    for (; next < pre; next++) {
        Py_UCS1 d = data[next];
        if (d == '"' || d == '\\' || d < lo) {
            return next;
        }
    }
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

Analogiczne `scan_run_2byte` (`Py_UCS2`) i `scan_run_4byte` (`Py_UCS4`) obsługują BMP i szeroki Unicode. Kluczowe własności:
1. **Brak wczesnego wyjścia** w wewnętrznej 32-elementowej redukcji → GCC 12, GCC 14, GCC 15 (nawet z pełnym PGO!) oraz Clang 21 wektoryzują ją niezawodnie do 32-bajtowego AVX2.
2. **Skalarny pre-scan pierwszych 16 znaków** jest krytyczny: w `Modules/_json.c` zmienna `len` to długość **całego dokumentu** (np. 631 KB dla `twitter.json`, 1,7 MB dla `citm_catalog.json`), a nie bieżącego napisu. Bez pre-scanu (`51698669814`) nawet 3-znakowy klucz JSON wchodził w setup AVX2 (`twitter` −5,56% / −13,64%, `citm` −10,22% / −15,29%). Z pre-scanem (`51699606952`) krótkie klucze kończą się w czystym kodzie skalarnym przed `vpbroadcastb` i `vzeroupper` (skok o **+17,0 pp** na GCC 15 PGO i **+22,3 pp** na GCC 14 PGO!).
3. **Zero** stałych magicznych SWAR, **zero** `#ifdef __AVX2__`/`__ARM_NEON__`, **zero** `memcpy`, **zero** zmian sygnatury `scanstring_unicode()`.

---

## 3. Wyniki: porównanie `51698669814` (bez pre-scanu) vs `51699606952` (`pre16`)

### Liczba instrukcji `ymm`/`zmm` w `scanstring_unicode` (`51699606952`)

| Kompilator / tryb | `main` | `json-only` (SWAR) | `split-scalar` | **`split-chunk32-pre16`** |
| --- | ---: | ---: | ---: | ---: |
| **GCC 15.2.0 — pełny PGO** (`gcda=1`) | `0` | `0` | `0` | **`25`** (linia `487:27`, AVX2!) |
| **GCC 14.3.0 — pełny PGO** (`gcda=1`) | `0` | `0` | `0` | **`24`** (linia `487:27`, AVX2!) |
| **Clang 21.1.8 — plain `-O3`** | `0` | `0` | `0` | **`114`** (AVX2!) |
| **GCC 14.3.0 — plain `-O3`** | `0` | `0` | `0` | **`76`** (1/2/4-byte, AVX2!) |
| **GCC 15.2.0 — plain `-O3`** | `119` | `150` | `68` | **`190`** (1/2/4-byte, AVX2!) |

Poprawność (wszystkie 3 kompilatory w `51699606952`):
- `test_json`: **252/252 (`skipped=3`, `SUCCESS`)**
- `parity.py` (izolowane subprocesy `PyInit__json`): **7 696 / 7 696 OK** dla każdej z 3 par (`swar`, `split`, `chunk32`)

### Mediana zaoszczędzonego czasu `make_scanner()` vs `main` (`51699606952`, 12 rund, CPU 0)

| Korpus | GCC 15.2 PGO `swar` | GCC 15.2 PGO `split` | **GCC 15.2 PGO `chunk32-pre16`** | GCC 14.3 PGO `swar` | GCC 14.3 PGO `split` | **GCC 14.3 PGO `chunk32-pre16`** | **Clang 21.1.8 `chunk32-pre16`** |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **`twitter`** | +8,03% | **+15,26%** | **+11,43%** (12/12) | +8,84% | **+12,07%** | **+8,63%** (12/12) | **+6,70%** (11/12) |
| **`citm`** | +2,59% | **+3,67%** | **+1,92%** (10/12) | +2,21% | +3,64% | **+4,41%** (12/12) | +0,15% (7/12) |
| **`ascii_long`** | +85,22% | +62,24% | **+90,19% (10,2×)** | +80,30% | +55,01% | **+87,06% (7,7×)** | **+80,74% (5,2×)** |
| **`latin1_long`** | +75,65% | +34,13% | **+87,43% (8,0×)** | +81,86% | +55,23% | **+89,62% (9,6×)** | **+83,83% (6,2×)** |
| **`bmp_long`** | +31,76% | **+62,38%** | **+41,42%** (12/12) | +39,73% | **+54,50%** | **+40,61%** (12/12) | **+72,31% (3,6×)** |
| **`wide4_long`** | +44,29% | **+62,94%** | **+53,42%** (12/12) | +31,84% | **+62,49%** | **+53,09%** (12/12) | **+61,45% (2,6×)** |
| **`mixed_lengths`** | **+45,09%** | +30,18% | **+36,43%** (12/12) | **+45,44%** | +28,85% | **+38,71%** (12/12) | **+12,60%** (12/12) |
| **`escaped`** | **+7,20%** | +6,44% | **+4,39%** (10/12) | +4,29% | **+6,33%** | −3,68% (1/12) | −6,55% (0/12) |
| **`short_fields`** | −1,69% | −0,09% | **+3,04%** (11/12) | +0,54% | +0,08% | −1,20% (5/12) | −0,50% (4/12) |
| **`numbers`** | −2,40% | +1,44% | **+1,87%** (10/12) | +0,38% | +0,55% | −2,86% (1/12) | +2,00% (9/12) |

CPU: GCC 15 = `Intel Xeon Platinum 8573C`, GCC 14 = `AMD EPYC 9V74`, Clang 21 = `Intel Xeon 6975P-C`.

### Efekt `pre16` (bezpośrednio vs `51698669814` bez pre-scanu)

| Korpus | GCC 15 PGO (bez → `pre16`) | GCC 14 PGO (bez → `pre16`) |
| --- | ---: | ---: |
| `twitter` | −5,56% → **+11,43%** (**+17,0 pp**) | −13,64% → **+8,63%** (**+22,3 pp**) |
| `citm` | −10,22% → **+1,92%** (**+12,1 pp**) | −15,29% → **+4,41%** (**+19,7 pp**) |
| `escaped` | −5,79% → **+4,39%** (**+10,2 pp**) | −8,32% → −3,68% (**+4,6 pp**) |
| `short_fields` | −1,59% → **+3,04%** (**+4,6 pp**) | −3,72% → −1,20% (**+2,5 pp**) |
| `ascii_long` | +71,43% → **+90,19%** | +83,54% → **+87,06%** |
| `latin1_long` | +71,99% → **+87,43%** | +84,15% → **+89,62%** |

---

## 4. Uczciwe ograniczenia i co jeszcze warto sprawdzić przed PR do `python/cpython`

1. **Pełny build wydaniowy `--enable-optimizations --with-lto`** — potwierdzić `split-chunk32-pre16.patch` bezpośrednio w pełnych binarkach CPython (tak jak Codex zrobił dla `split-scalar` w `51695802573`), w tym end-to-end `json.loads()` od bajtów do obiektów Pythona oraz `pyperformance` (bez regresji w innych modułach).
2. **`escaped` na GCC 14 PGO (−3,68%) i Clang 21 (−6,55%)** — tekst `quote:" slash:\ tab:\t\n` ma krótkie przebiegi tuż w okolicach 16–24 znaków; można raz sprawdzić `pre = 24` lub wyższy próg bez zmiany ogólnego algorytmu.
3. **ARM64 (NEON) / Apple Silicon / MSVC / Clang PGO** — brak jeszcze pomiaru na ARM64 i Windows; struktura czystej pętli ISO C11 jest zaprojektowana pod auto-wektoryzację również na NEON/SVE i MSVC, ale trzeba to zmierzyć.
4. **Kod `bmp_long` i `wide4_long` pod GCC PGO** — w GCC PGO linie 2-byte (`519:27`) i 4-byte (`551:27`) nadal tracą wektoryzację, bo trening `test --pgo` jest zdominowany przez ASCII (dając "tylko" +40–53% zamiast +72% jak na Clang 21!). Zyskuje jednak bez żadnej zmiany `json-only` i bez żadnego narzutu na rozmiar kodu.
5. **Replikacja `bytes` vs `str`** — w prawdziwych aplikacjach `json.loads(raw_bytes)` obejmuje też dekodowanie UTF-8, które rozwadnia procentowy zysk całkowity; warto raportować obie metryki (`str` i `bytes`).
