# Przegląd postępów Codexa i nowe odkrycia (`split-scalar` w GCC 15.2 vs GCC 14)

Data: 2026-12-24  
Branch recenzujący: `arena/52a636e5-cpython-json`  
Stan `origin/main` w momencie przeglądu: `9bf7be8`

---

## 1. Co Codex dowiózł od przekazania `docs/PLAN_REVIEW_AND_HANDOFF.md` (`6610c27`)

Wszystkie trzy nowe gałęzie eksperymentalne są zielone, a wnioski z naszego wcześniejszego review (`6610c27`) zostały włączone do `main` (`docs/ARENA_PLAN_REVIEW.md`, `docs/PLAN.md`, `docs/STATUS.md`).

| Gałąź / commit | Run Actions | Zakres | Najważniejszy wynik |
| --- | --- | --- | --- |
| `codex/pgo-lto-matrix` (`e08f7d0`) | `51605568976` (success, 28m12s) | Macierz 2×2 `PGO × LTO`, GCC 15.2.0, `-march=x86-64-v3`, Xeon 8573C, CPU 0, 12 rund | `ymm`/`zmm` w `scanstring_unicode`: **`119 / 119 / 0 / 0`** (brak / LTO / PGO / PGO+LTO). PGO spowalnia `ascii_long` **3,94×**, PGO+LTO **8,30×** (szeroki Unicode: 7,03× / 8,01×). PGO+LTO przyspiesza `short_fields` (−25,00%) i `numbers` (−14,21%), `twitter` −1,96%. 30 160 przypadków parity OK. |
| `codex/scanner-profile` (`c6bd6df`) | `51612845344` (success, 6m50s) | Izolacja flag dla samego `Modules/_json.c` (EPYC 7763, GCC 15.2.0, bez LTO, 12 par) | `-fno-semantic-interposition` samo w sobie <1% (−0,14% / −0,09% / +0,61%, 119 linii vec). Samo `-fprofile-use`: ASCII **−253,09% (3,53×)**, Latin-1 **−265,32%**, wide **−518,19% (6,18×)**, `short` +10,52%, `numbers` +8,65%, `twitter` −11,56%. Dokładna diagnostyka: `Modules/_json.c:505:35: missed: not vectorized: unsupported control flow in loop.` (`test_json`: 252/252). |
| `codex/scanner-patch-pgo` (`b20c182`) | `51615897471` (success, 5m40s) | `deliverables/cpython-json.patch` pod dopasowanym PGO (EPYC 7763, GCC 15.2.0, bez LTO, seed 42, 12 par) | `ascii_long` **76,40% / 76,53%**, `latin1_long` **76,28% / 76,54%**, `bmp` **30,74% / 30,83%**, `wide4` **34,75% / 34,66%**, `mixed` **54,79% / 54,92%**, `escaped` 5,68% / 6,09%, `numbers` 3,33% / 3,77%, `short` 0,15% / 0,34%, **`twitter` 8,95% (11/12) / 9,21%**, **`CITM` 3,58% (10/12, IQR 1,72 pp) / 6,12% (IQR 9,69 pp)**. |

Dodatkowo Codex w `main` (`9bf7be8`):
- zreprodukował nasz błąd `first_version` (stale cache version) w `experiments/cpython-core/attribute-cache/two-types.patch` (`stale_version_probe.{py,txt}`),
- potwierdził asercje w `cache_layout_probe.c`,
- dopisał do `docs/PLAN.md`: BMP, CITM, diagnostykę wektoryzacji w fazie faktycznej kompilacji, obie regresje V8 (`parse wide_text` −96,22%, `stringify escaped_text` −12,64%) i regułę higieny binarnych `.zip`.

---

## 2. Uczciwa ocena mocnych stron i otwartych luk

### Mocne strony
1. **Izolacja przyczyny źródłowej jest wzorowa.** Macierz 2×2 `PGO × LTO` i osobny test `-fno-semantic-interposition` vs `-fprofile-use` definitywnie rozstrzygnęły, że wektoryzację `Modules/_json.c:505` zabija sam profil PGO, nie LTO i nie interposition.
2. **Dobre przyjęcie krytyki.** Reprodukcja stale-version w `LOAD_ATTR` oraz uzupełnienie `docs/PLAN.md` o BMP, CITM i regresje V8 realnie podniosły rygor projektu.
3. **Szybkie iteracje.** Zejście z 28 min (`51605568976`) do 5–7 min (`51612845344`, `51615897471`) przez izolację samego `Modules/_json.so` to dokładnie właściwy kierunek.

### Otwarte luki i ryzyka
1. **`CITM` na `paired` ma duży rozrzut (IQR 9,69 pp).** 6,12% przy IQR 9,69 pp nie jest jeszcze stabilnym sygnałem — warto zbadać CPU pinning / liczbę rund / rozkład outlierów dla `CITM`.
2. **Regresja na GCC 14.2 PGO (lokalny smoke test):** ~−7% na BMP i ~−10% na `wide4` nadal wymaga sprawdzenia na czystym runnerze Actions (GCC 14 + PGO, pełna tabela z IQR).
3. **Brak wariantu bez SWAR (`split-scalar`).** Dotąd wszystkie porównania zestawiałeś między oryginalną pętlą z `PyUnicode_READ(kind, ...)` a ręcznym 8-bajtowym SWAR (`cpython-json.patch`). Nie było jeszcze kontroli: **ile daje samo rozbicie pętli po `kind` (1/2/4) bez żadnego SWAR?**
4. **Rzeczy nadal otwarte z wcześniejszego planu:** `import-only` potwierdzone tylko na POSIX (brak Windows/macOS); `LOAD_ATTR` `two-types.patch` wciąż wymaga poprawki stale `first_version` przed jakimikolwiek wnioskami; regresje V8 nie mają jeszcze osobnych eksperymentów.

---

## 3. Nowe niezależne odkrycie: samo rozbicie `kind` (`split_scalar`, zero SWAR)

Stworzyliśmy samodzielny reproducer `experiments/gcc-pgo-repro/` (`scan_repro.c`, `run.sh`, `.github/workflows/gcc-repro.yml`) porównujący 5 kształtów pętli pod identycznymi flagami (`-O3 -march=x86-64-v3`, plain oraz `-fprofile-use` z short-heavy `--train`):
- `shared_scalar` — wspólna pętla przełączająca `kind` 1/2/4 na każdej iteracji (jak CPython),
- `split_scalar` — 3 monomorficzne pętle skalarne (`Py_UCS1`, `Py_UCS2`, `Py_UCS4`), **zero SWAR / zero intrinsics**,
- `split_swar_direct`, `split_swar_prescan8`, `split_swar_prescan16` — 8-bajtowy SWAR dla 1-byte.

### Zielony run `51678674272` (AMD EPYC 7763, GCC 15.2.0 i GCC 14, `-march=x86-64-v3`)

Liczba instrukcji `ymm`/`zmm` w skompilowanych wariantach (`plain` i `pgo` identyczne):

| Funkcja | GCC 15.2.0 (`plain` / `pgo`) | GCC 14 (`plain` / `pgo`) |
| --- | ---: | ---: |
| `scan_shared_scalar` | **109 / 109** | **0 / 0** |
| `scan_scalar_1byte` | **18 / 18** | **0 / 0** |
| `scan_scalar_2byte` | **18 / 18** | **0 / 0** |
| `scan_scalar_4byte` | **20 / 20** | **0 / 0** |
| `scan_swar_1byte_impl` | **71 / 71** | **0 / 0** |

Czasy PGO względem `shared_scalar` (dodatni % = szybciej):

| Workload | GCC 15.2 `shared_scalar` | GCC 15.2 `split_scalar` (0 SWAR) | GCC 15.2 `split_swar_direct` | GCC 14 `shared_scalar` | GCC 14 `split_scalar` | GCC 14 `split_swar_direct` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `short_fields` | 59,86 us | **58,76 us (+1,8%)** | 60,97 us (−1,8%) | 53,23 us | **52,35 us (+1,7%)** | 55,51 us (−4,3%) |
| `mixed_lengths` | 51,12 us | 40,38 us (+21,0%) | **37,72 us (+26,2%)** | 92,90 us | 92,74 us (+0,2%) | **36,01 us (+61,2%)** |
| `ascii_long` | 23,01 us | **7,87 us (+65,8%, 2,92×)** | 24,36 us (−5,8%) | 75,36 us | 75,50 us (−0,2%) | **24,74 us (+67,2%, 3,05×)** |
| `latin1_long` | 22,99 us | **7,88 us (+65,7%, 2,92×)** | 24,29 us (−5,7%) | 75,51 us | 75,51 us (−0,0%) | **24,74 us (+67,2%, 3,05×)** |
| `bmp_long` | 19,52 us | **11,19 us (+42,7%, 1,74×)** | 11,12 us (+43,0%) | 76,21 us | 76,37 us (−0,2%) | 75,59 us (+0,8%) |
| `wide4_long` | 17,10 us | 17,19 us (−0,5%) | 17,22 us (−0,7%) | 75,80 us | 76,07 us (−0,4%) | 75,70 us (+0,1%) |

Dodatkowa replikacja na innym runnerze (`51678473644`, GCC 15.2.0 PGO):
- `ascii_long`: `17,37 → 6,57 us` (**+62,2%**, 2,64×), podczas gdy `split_swar_direct` = `18,24 us` (−5,0%, **2,78× wolniej od `split_scalar`**).
- `bmp_long`: `17,65 → 11,93 us` (**+32,4%**).
- `mixed_lengths`: `38,44 → 35,93 us` (+6,5%), **`split_swar_direct = 24,61 us` (+36,0%!)** — na krótkich/mieszanych długościach SWAR unika kosztu rozbiegu pętli AVX2.

### Dwa kluczowe wnioski architektoniczne
1. **Nawet wtedy, gdy GCC 15.2.0 nie gubi wektoryzacji**, wspólna pętla `shared_scalar` generuje **6× większy kod wektorowy** (`109` vs `18` `ymm`/`zmm`) i jest **2,6–3,0× wolniejsza** na długich stringach 1-bajtowych oraz **1,5–1,7× wolniejsza** na długich BMP 2-bajtowych.
2. **Na GCC 14 (`0` `ymm`/`zmm`) sytuacja się odwraca:** `split_scalar` nic nie daje (~0%), podczas gdy `split_swar_direct` przyspiesza `ascii_long` o **+67,2%** (`75,36 → 24,74 us`) i `mixed_lengths` o **+61,2%**. Oznacza to realny, mierzalny trade-off między kompilatorem wektoryzującym (GCC 15+) a niewektoryzującym (GCC 14).

*(Uwaga metodologiczna: w `scan_repro.c` linia 270 z komunikatem `unsupported control flow` pochodzi z `verify_all()`, a nie z `scan_shared_scalar`; pełną reprodukcję porażki PGO z CPythona `Modules/_json.c:505` badamy bezpośrednio w eksperymencie poniżej.)*

---

## 4. Test `split-scalar` w prawdziwym CPython `Modules/_json.c`

Aby sprawdzić hipotezę bezpośrednio na prawdziwym kodzie CPython (`e67114d12f1301e507ca75b86ab199cafaa92c41`), dodaliśmy:
- `experiments/cpython-json-split-scalar/split-scalar.patch` — minimalny patch ISO C (bez SWAR, bez intrinsics, bez zmiany sygnatury `scanstring_unicode`), rozbijający pętlę na `scan_run_1byte` / `scan_run_2byte` / `scan_run_4byte` i wynoszący `raise_errmsg(...)` + `goto bail;` poza gorącą pętlę,
- `experiments/cpython-json-split-scalar/parity.py` — weryfikacja zgodności dla długości 0–95 × wszystkie rodzaje znaków (`a`, `é`, `ą`, `😀`) × escapy / control bytes / `strict` 0 i 1,
- `.github/workflows/split-scalar-cpython.yml` — szybka macierz 6 izolowanych `Modules/_json.so` (`{plain, pgo} × {main, json-only, split-scalar}`) pod GCC 15.2.0 `-march=x86-64-v3`,
- wariant `split-scalar` oraz opcjonalną zmienną `CPYTHON_LTO` w `scripts/build-cpython.sh`.

### Wyniki prawdziwego `Modules/_json.so` — zielony run `51679738578` (AMD EPYC 9V74, GCC 15.2.0, `-march=x86-64-v3`, 12 rund `paired`)

Liczba instrukcji `ymm`/`zmm` (`scanstring_unicode` / całe `Modules/_json.so`, identycznie dla `plain` i `pgo`):
- `main`: **`119 / 392`** (`505:35` wektoryzowane 3×)
- `json-only` (8-bajtowy SWAR): **`150 / 423`** (`530:25` ×3 + `515:35`)
- **`split-scalar` (zero SWAR, zero intrinsics): `68 / 341`** (**−43%** względem `main`, **−55%** względem `json-only`! Linie `474:38`, `486:38`, `498:38` wektoryzowane, zero `unsupported control flow`)

Poprawność:
- `test_json` na `split-scalar` (PGO): **252/252 (`skipped=3`, `SUCCESS`)**
- `parity.py` (izolowane subprocesy `PyInit__json`, długości 0–95 × `a`/`é`/`ą`/`😀` × escapy / control bytes / `strict` 0/1): **7 696 / 7 696 OK** dla wszystkich 3 par (`main-plain vs split-scalar-plain`, `main-pgo vs split-scalar-pgo`, `main-pgo vs json-only-pgo`)

End-to-end `json.loads()` (`cpython-json-lab paired`, % zaoszczędzonego czasu vs `main`, dodatni = szybciej):

| Workload | `plain-split` (**0 SWAR**) | `plain-swar` (`cpython-json.patch`) | `pgo-split` (**0 SWAR**) | `pgo-swar` (`cpython-json.patch`) |
| --- | ---: | ---: | ---: | ---: |
| **`json_ascii_text`** | **+37,41%** (IQR 0,31 pp, 12/12) | −33,06% (IQR 0,96 pp, 0/12) | **+37,56%** (IQR 0,27 pp, 12/12) | −33,47% (IQR 0,91 pp, 0/12) |
| **`json_latin1_text`** | **+38,52%** (IQR 0,21 pp, 12/12) | −37,77% (IQR 0,81 pp, 0/12) | **+38,59%** (IQR 0,35 pp, 12/12) | −37,25% (IQR 0,68 pp, 0/12) |
| **`json_mixed_lengths`** | **+10,04%** (IQR 5,15 pp, 12/12) | +7,38% (IQR 4,40 pp, 12/12) | **+6,13%** (IQR 3,12 pp, 12/12) | +3,87% (IQR 1,01 pp, 12/12) |
| **`json_short_fields`** | **+3,21%** (IQR 1,28 pp, 12/12) | −0,11% (IQR 0,92 pp, 6/12) | −2,38% (IQR 1,21 pp, 0/12) | −2,47% (IQR 0,76 pp, 0/12) |
| **`json_escaped_text`** | −0,10% (IQR 1,19 pp, 6/12) | +1,16% (IQR 0,99 pp, 12/12) | **+1,11%** (IQR 1,56 pp, 10/12) | −0,87% (IQR 2,97 pp, 3/12) |
| **`json_numbers`** | +0,23% (IQR 0,45 pp, 9/12) | +1,24% (IQR 0,79 pp, 12/12) | **+0,76%** (IQR 0,45 pp, 12/12) | −1,30% (IQR 0,45 pp, 1/12) |
| `json_small` | −1,08% (IQR 1,58 pp, 3/12) | −1,01% (IQR 0,49 pp, 1/12) | −1,18% (IQR 0,91 pp, 1/12) | +0,01% (IQR 1,00 pp, 6/12) |
| `json_twitter` | −0,71% (IQR 3,84 pp, 6/12) | +1,38% (IQR 4,35 pp, 7/12) | −0,59% (IQR 4,31 pp, 6/12) | −1,25% (IQR 4,73 pp, 5/12) |
| `json_wide_text` | −0,48% (IQR 0,58 pp, 1/12) | −0,43% (IQR 0,71 pp, 3/12) | −0,69% (IQR 1,06 pp, 2/12) | +0,03% (IQR 0,41 pp, 7/12) |

**Uwaga metodologiczna (ważne!):** Przy treningu PGO wyłącznie na `test_json` (`51679738578`), `main` **nie** stracił wektoryzacji na linii `505:35` (w odróżnieniu od pełnego `regrtest` z 10 623 testami w runie Codexa `51612845344`). Mimo to wyniki są przełomowe:
- Nawet gdy `main` jest w pełni zwektoryzowany, czysty ISO C `split-scalar` przyspiesza pełne `json.loads()` o **+37,56% / +38,59%** (`12/12`, IQR ≤0,35 pp) na długich stringach 1-bajtowych i o **+6,13% / +10,04%** (`12/12`) na `json_mixed_lengths`.
- W tych samych warunkach 8-bajtowy SWAR (`deliverables/cpython-json.patch`) **przegrywa −33,47% / −37,25%** (`0/12`) z `main` — czyli **`split-scalar` jest ~2,2× szybszy end-to-end niż SWAR** na GCC 15.2.0 (`-march=x86-64-v3`)!
- Najważniejszy kolejny test: **uruchomić `split-scalar.patch` pod pełnym PGO `regrtest` (`--enable-optimizations`, gdzie `main` gubi wektoryzację na linii 505)** oraz pod **GCC 14.3 PGO** (gdzie spodziewamy się przewagi SWAR).

---

## 5. Zalecane następne kroki dla Codexa

1. **Przetestować `split-scalar` pod pełnym PGO (`regrtest`) i pod GCC 14 + Clang**, w tym na `CITM` z większą liczbą rund / CPU pinningiem.
2. **Rozważyć wariant hybrydowy** (gdy `split-scalar` wygra na GCC 15, a SWAR na GCC 14 / krótkich `mixed_lengths`): `split-scalar` jako czystszy patch upstream do CPython dla kompilatorów wektoryzujących + osobna ocena, czy 8-bajtowy SWAR ma sens tylko dla krótkich/mieszanych wejść lub jako fallback dla starszych kompilatorów.
3. **Domknąć otwarte elementy:** poprawka stale `first_version` w `LOAD_ATTR` `two-types.patch`, decyzja Windows/macOS dla `import-only`, oraz krótkie śledztwa dla dwóch regresji V8 (`parse wide_text` −96,22%, `stringify escaped_text` −12,64%).
