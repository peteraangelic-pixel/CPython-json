# Odtworzenie eksperymentów

Katalog `deliverables/` oraz check-outy projektów leżą obok siebie. Skrypty zapisują wyniki do `results/`. Pliki `cpython-import.patch` i `cpython-json.patch` można zastosować osobno. Oba zawierają test ukierunkowany na zachowanie zmienionego kodu.

| Źródło | Wersja |
|---|---|
| CPython, gałąź rozwojowa | `e67114d12f1301e507ca75b86ab199cafaa92c41` |
| CPython, oficjalne wydanie | `v3.14.11`, `28de0e370c679378fe11ef1de8aecc6df1329e99` |
| pyperformance | `726183e030a9e6f6bc6011854960297986dc9684` |
| pyperf | `2.10.0` |
| yyjson | `0.12.0` |
| simdjson | `v4.2.4` |

## Budowa CPythona

Utwórz trzy check-outy o nazwach `cpython`, `cpython-3.14.11` i `cpython-candidate`. Pierwszy i trzeci powinny wskazywać ten sam commit rozwojowy. Zastosuj obie łatki w `cpython-candidate`.

```bash
git -C cpython-candidate apply ../deliverables/cpython-import.patch ../deliverables/cpython-json.patch
mkdir -p build/main build/release build/candidate results
(cd build/main && ../../cpython/configure --without-ensurepip && make -j2)
(cd build/release && ../../cpython-3.14.11/configure --without-ensurepip && make -j2)
(cd build/candidate && ../../cpython-candidate/configure --without-ensurepip && make -j2)
```

Wybierz dostępny rdzeń w `taskset` i `--affinity` przed uruchomieniem. Na użytej maszynie był to rdzeń 1. Katalogi `pyperf` i `pyperformance` zawierają podane wersje repozytoriów. Stosowane jest domyślne `-O3` z konfiguracji CPythona i nie włączono PGO ani LTO.

```bash
bash deliverables/run_checks.sh
bash deliverables/run_pyperformance.sh
taskset -c 1 python3 deliverables/bench_cpython.py \
  --python release=build/release/python --python main=build/main/python \
  --python candidate=build/candidate/python --output results/cpython.json
python3 deliverables/summarize.py cpython results/cpython.json
```

Skrypt `run_checks.sh` wywołuje również test programu NDJSON. Zbuduj go przed uruchomieniem skryptu lub uruchom najpierw jego polecenia dotyczące CPythona.

## Budowa i pomiary NDJSON

Katalogi `yyjson` i `simdjson` zawierają wymienione wydania. Skrypt tworzy syntetyczne komunikaty telemetryczne i plik rekordów na podstawie próbki dostarczonej przez simdjson. Dane są wczytane i podzielone na rekordy przed pomiarem. Badamy pełne parsowanie każdego rekordu oraz odczyt dwóch pól.

```bash
bash deliverables/run_ndjson.sh
python3 deliverables/summarize.py ndjson results/ndjson-telemetry.csv
python3 deliverables/summarize.py ndjson results/ndjson-twitter.csv
```

Bramka poprawności porównuje całe drzewa wyników wersji yyjson oraz oba pola każdego rekordu z wynikiem z simdjson. Mały test sprawdza poprawne przejście na standardowy alokator po wyczerpaniu bufora i odrzucanie niepoprawnego JSON-u. Czas konfiguracji i wczytania plików pozostaje poza pomiarem. Pomiar obejmuje zwolnienie wyniku po przetworzeniu każdego rekordu.

Można także uruchomić oba skanery `_json` w tym samym procesie. Użyj bibliotek z kompilacji dla tej samej architektury i tego samego commitu CPythona.

```bash
taskset -c 1 build/main/python deliverables/bench_json_same_process.py \
  build/main/build/lib.*/_json.*.so build/candidate/build/lib.*/_json.*.so \
  results/json-same-process.json
```
