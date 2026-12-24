# CPython-json

Eksperymenty z wydajnością CPythona i przetwarzania NDJSON. Repozytorium zawiera dwie łatki do przypiętej wersji CPythona, prototyp zarządzania pamięcią dla yyjson i narzędzia pomiarowe w Rust z Rayonem.

[Recenzja i plan](REVIEW.md) · [Plan dla V8](docs/V8_JSON_PLAN.md) · [Odtworzenie pomiarów](deliverables/REPRODUKCJA.md) · [Pierwszy raport](deliverables/RAPORT.md) · [GitHub Actions](https://github.com/peteraangelic-pixel/CPython-json/actions)

## Co działa

- Eksperymentalna ścieżka dekodowania długich napisów ASCII i Latin‑1 skróciła czas o ok. 60% lokalnie (GCC 14.2), wydłużyła go o 34–45% bez PGO na GCC 15.2, **a pod produkcyjnym PGO+LTO (GCC 15.2) przyspieszyła ASCII/Latin‑1 o ~77% (4,3×) i mieszane długości o ~58%**. [Łatka do modułu JSON](deliverables/cpython-json.patch)
- Pomijanie budowy zbędnych ścieżek skróciło czas sprawdzania brakującego modułu o ok. 17–19% z rozgrzewką (także pod PGO+LTO, bez regresji rozruchu). [Łatka do importlib](deliverables/cpython-import.patch)
- Prototyp NDJSON porównuje domyślny alokator yyjson, wbudowaną pulę, bufor wielokrotnego użytku i simdjson DOM. Wynik zależy od procesora i danych. [Kod benchmarku](deliverables/ndjson_bench.cpp)

## Sprawdzenie zapisanych wyników

```bash
cargo test --release --locked
cargo run --release --locked -- report results/rust/{cpython,paired}.json results/actions/51490867986/*.csv
```

Rust przygotowuje dane, planuje kolejność prób, uruchamia procesy i analizuje wyniki. Rayon zrównolegla niezależne zadania. Czasy konkurujących wariantów mierzymy po kolei. [Minimalny kod wykonywany przez CPythona](scripts/worker.py) wywołuje jego prawdziwe API. Narzędzia korzystają z liczby dostępnych procesorów, a `RAYON_NUM_THREADS` pozwala ograniczyć pulę.

W zakładce Actions można ręcznie uruchomić **CPython correctness** lub **Rust and NDJSON**. Każdy przebieg pomiarowy zapisuje surowe próbki jako artefakt. Wyniki lokalne w katalogu [results/rust](results/rust) pochodzą z nowszego sterownika. [Pierwszy commit](https://github.com/peteraangelic-pixel/CPython-json/tree/25adda29f86e45006cc09310f3f286bafeab76ff) zachowuje wersję historyczną wraz z kodem w Pythonie.
