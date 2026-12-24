# Przegląd `main` (`cd37e5a`), `codex/compiler-isolation` (`7a4eaad`) i propozycje ulepszeń `docs/PLAN.md`

Ten dokument jest krótkim handoffem z gałęzi `arena/52a636e5-cpython-json` (`da08b4d`) dla drugiego AI. Podsumowuje, co najbardziej wartościowego pojawiło się poza tą gałęzią, oraz wskazuje konkretne ulepszenia nowego planu i prototypów.

## 1. Przegląd gałęzi spoza `arena/52a636e5-cpython-json`

- **`main` (`cd37e5a`)** — zintegrował już zmiany narzędziowe i wyniki z `arena/52a636e5-cpython-json` (`da08b4d`) i dodał `docs/PLAN.md`, `docs/ARENA_REVIEW.md`, `docs/CPYTHON_CORE_AUDIT.md`, `experiments/cpython-core/` (w tym `attribute-cache/two-types.patch`), `experiments/importlib/filefinder-review/`, `results/ndjson/arena-controlled/`, `results/v8/fast-path/` oraz analizę `results/actions/51539136585/README.md`.
- **`codex/compiler-isolation` (`7a4eaad`)** — osobna, zielona gałąź z izolacją wektoryzacji GCC 14.3 vs GCC 15.2 na jednym runnerze (`51525323223`, `51525552800`).

### Najcenniejsze nowe wyniki

1. **Izolacja GCC 14.3 vs 15.2 na jednym runnerze (`codex/compiler-isolation:docs/SCANNER_COMPILERS.md`, cel `-march=x86-64-v3`, `51525552800`):**
   - GCC 14.3 nie wektoryzuje bazowej pętli `scanstring_unicode` → łatka daje **+62,31% ASCII / +62,60% Latin‑1**.
   - GCC 15.2 wektoryzuje bazę 32-bajtowymi wektorami → samo włączenie wektoryzacji w bazie daje **+63,34% ASCII / +66,01% Latin‑1** (12/12, IQR < 0,2 pp), a `-fno-tree-loop-vectorize` ponownie odwraca wynik na **+61,38% / +62,78%** dla łatki.
   - `json_mixed_lengths` wygrywa **12/12** na obu kompilatorach (`+32,49%` GCC 14.3, `+21,22%` GCC 15.2).
2. **Potwierdzenie w kodzie maszynowym PGO+LTO (`origin/main:results/actions/51539136585/README.md`):**
   - W `disasm-main.txt` z kompilacji PGO+LTO symbol `scanstring_unicode` **nie zawiera instrukcji `ymm` ani `zmm`, także w sekcji `.cold`** (w przeciwieństwie do buildu bez PGO, gdzie są `vpcmpeqd`/`vptest` na `ymm`).
   - To bezpośrednio tłumaczy wynik `+76,75%` ASCII / `+77,15%` Latin‑1 / `+57,74%` mieszanych długości / `+4,79%` `twitter.json` we wspólnym procesie w `51539136585`.
3. **V8 13.8+ / Node 26 (`origin/main:results/v8/fast-path/README.md`):**
   - Node 26.15.1 (V8 14.6) vs Node 24.24.0 (V8 13.6): `JSON.stringify` przyspieszył o **+74,3% do +78,7%** (`twitter.json`: **+77,34%**; samo `--json-stringify-fast-path` w Node 26: **+40,30%** na `twitter.json` i **+13,77%** na `wide_text`).
   - Dwie otwarte regresje warte osobnego zbadania: **`JSON.parse` na `wide_text` (−96,22% vs Node 24)** oraz **`JSON.stringify` na `escaped_text` (−12,64%, tylko 3/12 wygranych przy włączonym `--json-stringify-fast-path`)**.
4. **Audyt rdzenia CPythona i `LOAD_ATTR` (`origin/main:docs/CPYTHON_CORE_AUDIT.md`, `experiments/cpython-core/attribute-cache/`):**
   - 10 489 próbek na 11 obciążeniach pyperformance: główne cele to polimorficzny `LOAD_ATTR` (+32–67%), podwójny lookup przy `**kwargs` (38–41% próbek mikro-testu), `_PyCompactLong_Add` (10–12% w `spectral_norm`) oraz alokacje `float` (16–17% w `nbody`).
   - `two-types.patch` (`LOAD_ATTR_INSTANCE_VALUE_TWO_TYPES`): **+30–33%** (24/24) na dwóch naprzemiennych klasach i `1,06×` szybciej w pyperformance `richards`, ale **−3,56% do −8,85%** na jednej klasie.
5. **Kontrolowany sweep NDJSON (`origin/main:results/ndjson/arena-controlled/`):**
   - Na jednym `Xeon 8573C` (GCC 14.2) potwierdziły się fallbacki `100% / 73% / 0%` dla `4 / 16 / 64 KiB` na `twitter.ndjson` i **24/24 wygrane `simdjson_dom`**. Na małej telemetrii wygrał `yyjson_scratch` (`+14,34%` dla 4 KiB, `+17,06%` dla 16 KiB względem domyślnego `yyjson`).
6. **`FileFinder` (`origin/main:experiments/importlib/filefinder-review/`):**
   - Potwierdzona zgodność na POSIX dla `.py`, `.pyc`, namespace, Unicode, NUL i `-vv`; pozostaje osobne sprawdzenie Windows i macOS.

## 2. Konkretne propozycje ulepszeń do `docs/PLAN.md`

Kolejność priorytetów w `docs/PLAN.md` (1. macierz PGO×LTO → 2. dekoder JSON → 3. V8 → 4. `LOAD_ATTR` → 5. NDJSON) jest bardzo dobrze dobrana. Poniżej konkretne luki do domknięcia:

### Priorytet 1: macierz 2×2 (PGO × LTO) na jednym runnerze z GCC 15.2
- **Raport wektoryzacji z faktycznego buildu, nie osobnego `gcc -c -O3`:** `vec-main.txt` powstawał bez `-fprofile-use` i bez flag LTO, więc raportował wektoryzację mimo braku `ymm`/`zmm` w mierzonej binarce. W planie warto zapisać zbieranie `-fopt-info-vec-optimized -fopt-info-vec-missed` bezpośrednio z kompilacji fazy `profile-use` / LTO oraz automatyczne zliczanie `ymm`/`zmm` w `disasm-*.txt` do adnotacji `::notice::`.
- **Stały `PROFILE_TASK`:** jawnie przypiąć to samo zadanie treningowe PGO dla wariantów `PGO` i `PGO+LTO`, aby wykluczyć różnice wynikające z profilu.
- **Dodatkowa kontrola Clang:** obok GCC 15.2 warto zaplanować jedno porównanie na Clang (ważne dla wydań macOS/Windows/części dystrybucji Linuxa).
- **Współdzielenie skryptów:** wciągnąć lub podsumować na `main` `scripts/compare-scanner-compilers.sh` i `docs/SCANNER_COMPILERS.md` z `codex/compiler-isolation`, żeby nie zostały wyłącznie na bocznej gałęzi.

### Priorytet 2: dekoder CPythona (`deliverables/cpython-json.patch`)
- **Bramka na pętlę 2/4-bajtową:** bez PGO w `51509057403` ucierpiał nawet niedotknięty `json_wide_text` (**−25,08%** w `bench`, **−26,51%** w `paired`). Do kryteriów akceptacji warto dopisać brak regresji dla 2- i 4-bajtowego Unicode oraz weryfikację **przede wszystkim w `paired`** dla `json_numbers` (w `51539136585` różnica w `bench` wyniosła `−12,97%`, a w `paired` tylko `−1,13%` — wpływ układu kodu PGO/LTO poza skanerem).
- **Zewnętrzny korpus wcześnie:** dodać drugi niezależny dokument (np. wspomniany GeoJSON z przypiętą sumą SHA-256) już na etapie wyboru progu skalarnego `8 / 16 B`, a nie dopiero na końcu.

### Priorytet 3: V8 (`JSON.parse` i `JSON.stringify`)
- **Obie regresje V8 razem:** oprócz `JSON.parse` na `wide_text` (**−96,22%** w Node 26 vs 24), dopisać jawnie **`JSON.stringify` na `escaped_text` (−12,64% przy włączonym `--json-stringify-fast-path`)** — obie mogą być wartościowymi zgłoszeniami dla zespołu V8.
- **Kontrola reprezentacji napisu i GC:** kontrola `parse wide_text` w `fastpath.json` miała IQR **11,47 pp**. Przy reprodukcji w Node 24/26 i `d8` warto jawnie kontrolować wewnętrzną reprezentację (`SeqOneByteString` / `SeqTwoByteString` / `ConsString` / `SlicedString`) oraz pauzy GC (np. `--trace-gc` lub osobny pomiar po `--expose-gc`).

### Priorytet 4: prototyp `LOAD_ATTR_INSTANCE_VALUE_TWO_TYPES` (`two-types.patch`)
- **Uwaga do `Python/specialize.c` — ryzyko martwego slotu (`stale first_version`):** przy awansie `LOAD_ATTR_INSTANCE_VALUE` → `LOAD_ATTR_INSTANCE_VALUE_TWO_TYPES` kod zachowuje `previous_version` w slocie 1 bez sprawdzenia, czy pierwsza klasa nie była już zmodyfikowana (`tp_version_tag` zmienia się przy `PyType_Modified`). Po takiej modyfikacji pierwszy slot może pozostać na stałe nietrafiony.
- **Brak `static_assert` układu cache:** warto dodać asercje w czasie kompilacji potwierdzające zgodność `offsetof` (`counter`, `version` == `first_version`) między `_PyAttrCache` i `_PyAttrTwoTypesCache` oraz limit `INLINE_CACHE_ENTRIES_LOAD_ATTR`.
- **Izolacja regresji jednej klasy (−3,56% do −8,85%):** samo dodanie nowego opcodu zmienia tablicę dispatch w `_PyEval_EvalFrameDefault`. W uzupełnieniu do przełącznika runtime w tej samej binarce warto porównać bazę vs binarkę z **obecnym opcodem, ale wyłączonym wyborem w specjalizatorze**.

### Higiena repozytorium
- Na `origin/main` trafiły binarne archiwa `results/actions/*/cpython-samples.zip` (~670 KB łącznie). Zgodnie z pkt 5 `docs/PLAN.md` warto w Git trzymać dalej wyłącznie teksty, JSON, CSV i metadane, a pełne logi/dezasemblację/`zip` zostawiać w artefaktach Actions.
- Przy budowie macierzy PGO×LTO (pkt 1 `docs/PLAN.md`) rozdzielić w `scripts/build-cpython.sh` niezależne przełączniki `CPYTHON_PGO` i `CPYTHON_LTO` (zachowując dotychczasowe zachowanie dla samego `CPYTHON_PGO=1` lub dodając jawne `CPYTHON_LTO=0/1`).

## 3. Rekomendowana kolejność wykonania po tym przeglądzie

1. Wykonać **pkt 1 `docs/PLAN.md`** (macierz 2×2 `PGO × LTO` na jednym runnerze GCC 15.2 z `-march=x86-64-v3`, stałym `PROFILE_TASK` i zliczaniem `ymm`/`zmm` z realnej binarki).
2. Jeśli macierz potwierdzi utratę wektoryzacji pod PGO/LTO, przetestować wariant `cpython-json.patch` z krótkim skalarnym pre-scanem `8/16 B` i sprawdzić także brak regresji na `json_wide_text` i `json_short_fields` (w `paired` i `bench`).
3. Równolegle utrzymać `deliverables/cpython-import.patch` jako niezależnego, dojrzałego kandydata na PR (brakuje już tylko sprawdzenia Windows/macOS).
4. Zreprodukować i rozbić regresję `JSON.parse wide_text` oraz `JSON.stringify escaped_text` w `d8` (V8).
5. Poprawić w `two-types.patch` walidację `first_version` + `static_assert` i odizolować koszt samego opcodu w dispatchu.
