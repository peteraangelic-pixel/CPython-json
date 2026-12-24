# Powtarzanie pomiarów

Polecenia uruchamiaj w katalogu głównym repozytorium na Linuksie z Git, GCC, G++, Pythonem 3 i stabilnym Rustem. Pierwotne skrypty oraz instrukcje dla obu eksperymentów znajdują się w [pierwszym commicie](https://github.com/peteraangelic-pixel/CPython-json/tree/25adda29f86e45006cc09310f3f286bafeab76ff/deliverables). Nowe narzędzia zapisują pomiary w ignorowanym przez Git katalogu `work`.

## Budowa i odczyt danych historycznych

```bash
cargo test --release --locked
cargo build --release --locked
lab=target/release/cpython-json-lab
"$lab" report results/cpython.json results/json-same-process.json results/*.csv
"$lab" report results/rust/{cpython,paired}.json
```

Dodatnia zmiana oznacza skrócenie czasu. Program liczy medianę procentowych zmian w parach i podaje liczbę wygranych. Każda para obejmuje identyczne dane. Dla NDJSON czas prototypu odnosimy do każdego z trzech pozostałych wariantów. Dla CPythona punktem odniesienia jest czysta wersja rozwojowa. Surowe czasy CPythona są w sekundach.

## Biblioteki i dane NDJSON

```bash
mkdir -p work/results
git clone --branch 0.12.0 --depth 1 https://github.com/ibireme/yyjson.git work/yyjson
git clone --branch v4.2.4 --depth 1 https://github.com/simdjson/simdjson.git work/simdjson
bash scripts/native.sh
```

Skrypt sprawdza sumy obu plików wejściowych. Używa 16 tys. rekordów syntetycznych i 100 wpisów Twitter powtórzonych 30 razy. Pomiar obejmuje pełne parsowanie, odczyt dwóch pól i zwalnianie wyników. Odczyt pliku i podział na wiersze odbywają się przed pomiarem. Program C++ porównuje pełne drzewa trzech wariantów yyjson, a także dwa pola każdego rekordu z wynikiem simdjson.

## Koszt generowania danych

```bash
mkdir -p work/legacy/deliverables
git show 25adda2:deliverables/make_corpora.py > work/legacy/deliverables/make_corpora.py
ln -s ../simdjson work/legacy/simdjson
cargo run --release --locked --example generator > work/results/generator.csv
```

Wymaga historii Git z pierwszym commitem. Pomiar obejmuje uruchomienie procesu, generowanie danych i zapis plików. Poza czasem pomiaru każda próba Rusta sprawdza zgodność z generatorem w Pythonie. Pierwsza runda rozgrzewa pamięć podręczną. Zapisanych jest 12 rund ze zmienną kolejnością.

## CPython

```bash
bash scripts/build-cpython.sh
base=work/build/main
candidate=work/build/candidate
twitter=work/simdjson/jsonexamples/twitter.json
"$lab" check "$base/python" "$candidate/python"
"$lab" bench "$twitter" work/results/cpython.json "$base/python" "$candidate/python"
"$lab" paired "$twitter" work/results/paired.json "$base/python" \
    "$base"/Modules/_json.*.so "$candidate"/Modules/_json.*.so
```

Budowa wymaga świeżych katalogów `work/cpython*`. Skrypt pobiera commit `e67114d12f1301e507ca75b86ab199cafaa92c41` i buduje wersję bazową oraz wariant z obiema łatkami. Dla wydania 3.14.11 można dodać ścieżkę do trzeciego interpretera na końcu polecenia `bench`. Lokalne próby korzystały z kompilacji GCC 14.2 z `--without-ensurepip`, bez PGO i LTO, z przypięciem do rdzenia 1. Actions korzysta z dostępnych procesorów maszyny. Zmienna `LAB_ROUNDS` ustala liczbę rund, domyślnie 12, wielokrotność sześciu. Liczbę wątków do przygotowania danych i kontroli ustawia `RAYON_NUM_THREADS`.

W trybie `paired` każdy proces ładuje oba moduły rozszerzeń tego samego ABI. W kolejnych rundach zmienia się kolejność ładowania i pomiaru. Próbki skryptów historycznych i Rust różnią się m.in. formatowaniem dokumentów i generatorem liczb. Porównuj warianty w obrębie jednej serii.

## Oficjalne obciążenia pyperformance

```bash
git clone --depth 1 --branch 2.10.0 https://github.com/psf/pyperf.git work/pyperf
git init work/pyperformance
git -C work/pyperformance fetch --depth 1 https://github.com/python/pyperformance.git 726183e030a9e6f6bc6011854960297986dc9684
git -C work/pyperformance checkout --detach FETCH_HEAD
bash deliverables/run_pyperformance.sh
```

Każde uruchomienie tworzy nowy katalog wyników, aby uniknąć porównywania z pomiarami pozostawionymi przez poprzednie wersje kodu.
