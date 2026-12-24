# CPython-json

Eksperymenty z wydajnością CPythona i przetwarzania NDJSON. Repozytorium zawiera dwie łatki do przypiętej wersji CPythona, prototyp zarządzania pamięcią dla yyjson i narzędzia pomiarowe w Rust z Rayonem.

[Stan prac](docs/STATUS.md) · [Plan i budżet eksperymentów](docs/PLAN.md) · [Recenzja](REVIEW.md) · [Plan dla V8](docs/V8_JSON_PLAN.md) · [Odtworzenie pomiarów](deliverables/REPRODUKCJA.md) · [Pierwszy raport](deliverables/RAPORT.md) · [GitHub Actions](https://github.com/peteraangelic-pixel/CPython-json/actions)

## Audyt rdzenia CPythona

[Wnioski i plan eksperymentów](docs/CPYTHON_CORE_AUDIT.md) · [Kod pomiarów, surowe profile i CSV](experiments/cpython-core/) · [Porównanie GCC 14 i 15 dla JSON](https://github.com/peteraangelic-pixel/CPython-json/blob/7a4eaad70656803dcf052e5972f09765837f362f/docs/SCANNER_COMPILERS.md)

[Wyniki dekodera JSON z gałęzi arena przy PGO i LTO](results/actions/51539136585/README.md) · [Porównanie wersji V8 i szybkiej ścieżki serializacji](results/v8/fast-path/README.md) · [Wspólny przegląd prac obu agentów](docs/ARENA_REVIEW.md)

## Co działa

- Eksperymentalna ścieżka dekodowania długich napisów ASCII i Latin‑1 skróciła czas o ok. 60% lokalnie pod GCC 14.2, a na runnerze z GCC 15.2 bez PGO wydłużyła go o 34–45%. W przebiegu GCC 15.2 z PGO i LTO skróciła czas długich napisów o ok. 77%, a mieszanych długości o ok. 58%. [Łatka do modułu JSON](deliverables/cpython-json.patch)
- Pomijanie budowy zbędnych ścieżek skróciło czas sprawdzania brakującego modułu o 16,77% w rozgrzanej kompilacji z PGO i LTO. Zwykły rozruch zmienił się o mniej niż 1% w tym przebiegu. [Łatka do importlib](deliverables/cpython-import.patch)
- Prototyp NDJSON porównuje domyślny alokator yyjson, wbudowaną pulę, bufor wielokrotnego użytku i simdjson DOM. Wynik zależy od procesora i danych. [Kod benchmarku](deliverables/ndjson_bench.cpp)

## Sprawdzenie zapisanych wyników

```bash
cargo test --release --locked
cargo run --release --locked -- report results/rust/{cpython,paired}.json results/actions/51490867986/*.csv
```

Rust przygotowuje dane, planuje kolejność prób, uruchamia procesy i analizuje wyniki. Rayon zrównolegla niezależne zadania. Czasy konkurujących wariantów mierzymy po kolei. [Minimalny kod wykonywany przez CPythona](scripts/worker.py) wywołuje jego prawdziwe API. Narzędzia korzystają z liczby dostępnych procesorów, a `RAYON_NUM_THREADS` pozwala ograniczyć pulę.

W zakładce Actions można ręcznie uruchomić **CPython correctness** lub **Rust and NDJSON**. Każdy przebieg pomiarowy zapisuje surowe próbki jako artefakt. Wyniki lokalne w katalogu [results/rust](results/rust) pochodzą z nowszego sterownika. [Pierwszy commit](https://github.com/peteraangelic-pixel/CPython-json/tree/25adda29f86e45006cc09310f3f286bafeab76ff) zachowuje wersję historyczną wraz z kodem w Pythonie.
