# Izolacja profilu GCC w module `_json`

Eksperyment następuje po [macierzy konfiguracji całego CPythona](../../results/actions/51605568976/). Zastępuje pełne kompilacje czterema wariantami samego modułu `_json` w jednym interpreterze. Porównuje wpływ informacji z profilu z wpływem flagi `-fno-semantic-interposition`, bez LTO. Używa niezmienionego `Modules/_json.c` z przypiętej rewizji CPythona.

| Wariant | Dane profilu | `-fno-semantic-interposition` |
| --- | --- | --- |
| `default` | wyłączone | wyłączona |
| `no-interposition` | wyłączone | włączona |
| `profile` | włączone | wyłączona |
| `profile-no-interposition` | włączone | włączona |

Zbuduj bazę CPythona na x86-64-v3 i wskaż przypięty dokument Twittera z simdjson. Po kompilacji Rust uruchom skrypt z katalogiem budowania CPythona i pustym katalogiem wyników.

```bash
BUILD_VARIANTS=main CPYTHON_RUN_TESTS=0 EXTRA_CFLAGS=-march=x86-64-v3 bash scripts/build-cpython.sh
cargo build --release --locked
bash experiments/json-scanner-pgo/run.sh work/build/main "$TWITTER" work/scanner-profile
```

Skrypt szkoli każdy wariant profilowy tym samym zestawem `test --pgo` i zapisuje pełny log treningu. Kompilacja kończy się błędem przy brakujących danych profilu albo wykrytej niezgodności. Wszystkie cztery końcowe moduły przechodzą `test_json`. Sterownik w Rust mierzy je parami na jednym CPU w przeplatanej kolejności AB/BA i weryfikuje identyczność wyników dekodowania każdego dokumentu. Raport wektoryzacji pochodzi z kompilacji mierzonego modułu. Deasemblacja obejmuje symbol `scanstring_unicode` i nazwane warianty tego symbolu, w tym `.cold`.

Do próby działania można ograniczyć trening do `test_json`, podając go po ścieżce katalogu wyników. `LAB_ROUNDS=4` ogranicza liczbę par rozpoznawczych. Krańcowe wartości czasów dotyczą poszczególnych dokumentów i wspólnego procesu. Pełne konfiguracje wydaniowe mają też profil interpretera i opcjonalne LTO, więc wyniki obu eksperymentów należy czytać razem.

[Wyniki GCC 15.2.0 i wycinek diagnostyki](../../results/actions/51612845344/)

## Porównanie łatki przy tych samych flagach PGO

Ustaw `SCANNER_PATCH_CATALOG` na `jsonexamples/citm_catalog.json` z tej samej przypiętej rewizji simdjson co dokument Twittera. Skrypt sprawdza jego SHA-256. Kompiluje bazowy skaner, wariant SWAR i wariant split-scalar z użyciem profilu oraz `-fno-semantic-interposition`, bez LTO. Każdy moduł przechodzi ten sam trening z własnym profilem, stałym ziarnem testów i stałym `PYTHONHASHSEED`. Łatka dotyczy kopii źródeł i testu CPythona w katalogu roboczym.

```bash
SCANNER_PATCH_CATALOG="$CITM_CATALOG" bash experiments/json-scanner-pgo/run.sh \
    work/build/main "$TWITTER" work/scanner-patch
```

Porównanie obejmuje `json.loads()` we wszystkich trzech wariantach w zrównoważonej kolejności oraz osobne porównania każdej łatki z bazą we wspólnym procesie. Wszystkie moduły używają tego samego interpretera. Kontrole obejmują krótkie pola, liczby, sekwencje ucieczki, reprezentacje Unicode o szerokości jednego, dwóch i czterech bajtów oraz oba dokumenty. Poza `test_json` skrypt uruchamia rozszerzony test skanera z łatki i sprawdza zgodność każdej łatki z bazą w 30 160 przypadkach. Split-scalar przechodzi też 7 696 prób bezpośredniego skanowania.

[Wyniki porównania łatki na GCC 15.2.0](../../results/actions/51615897471/)

## Kontrola GCC 14 i pełnych kompilacji z LTO

Workflow **JSON scanner compiler and release checks** uruchamia dwie niezależne próby. Zadanie `gcc14-module` buduje jeden interpreter i trzy moduły profilowe. Zadanie `gcc15-release` buduje trzy pełne interpretery CPythona z PGO i LTO, a standardowy trening ma przypięte ziarno 42. Obie próby mierzą identyczne korpusy po 12 rund na jednym logicznym CPU w każdym zadaniu. Różne maszyny mogą mieć inne bezwzględne czasy.

W zadaniu wydaniowym `CPYTHON_VERIFY_JSON_PGO=1` utrwala program treningowy, weryfikuje plik profilu kompilowanego modułu oraz zachowuje polecenie kompilacji z `-fprofile-use`. Test porównuje `json.loads()` z modułem naturalnie importowanym przez każdy interpreter.

[Kontrola na GCC 14.3](../../results/actions/51695802573/gcc14-module/) · [Lokalne GCC 14.2](../../results/actions/51695802573/local-gcc142/) · [Pełne PGO i LTO na GCC 15.2](../../results/actions/51695802573/gcc15-release/)
