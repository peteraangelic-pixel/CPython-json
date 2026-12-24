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
