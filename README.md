# CPython-json

Eksperymenty z wydajnością CPythona i przetwarzania NDJSON. Repozytorium zawiera trzy łatki do przypiętej wersji CPythona (dwie wersje skanera JSON i jedną do importlib), prototyp zarządzania pamięcią dla yyjson i narzędzia pomiarowe w Rust z Rayonem.

<details>
<summary><b>English summary</b></summary>

Measured, reproducible performance work on CPython and JSON, with the raw samples and
CI runs kept in the repository. Main findings:

* **The release configuration regresses JSON text decoding.** In one Actions job, one
  runner and one compiler (GCC 15.2.0), the same commit decodes a long ASCII string
  **8.3× slower** with `--enable-optimizations --with-lto` than with default flags
  (145.1 µs vs 17.4 µs), while short fields and numbers get 25% and 14% faster. The
  loaded `_json` module shows 119 `ymm`/`zmm` instruction lines in the plain build and
  none in both PGO builds: the vectorizer gives up on `scanstring_unicode`. Open
  questions: which compiler the official builds use, and whether Clang/ARM64 behave the
  same. [Evidence and gaps](docs/PGO_REGRESJA_JSON.md)
* **A compiler-independent scanner.** [Patch v2](deliverables/cpython-json-v2.patch)
  replaces the byte loop with an explicit 16-byte SSE2 block plus a portable 8-byte
  SWAR fallback, locates the terminator with `ctz`, and covers object keys and chunks
  after an escape. Locally (GCC 12.2, no PGO): +82.6% long ASCII, +81.4% Latin-1,
  +56.9% mixed lengths, +33.3% long keys, +7.3% escaped text, no change on numbers or
  4-byte Unicode. 153,728 `scanstring` outcomes are identical to the unpatched build
  and to `json.decoder.py_scanstring`. [Design and limits](docs/SCANSTRING_SIMD.md)
* **Missing-module imports.** Skipping path construction for names absent from the
  directory cache shortens a controlled cache miss by **16.8%** under PGO+LTO with no
  measurable start-up regression. [Patch](deliverables/cpython-import.patch)
* **Negative results are kept**: the yyjson scratch allocator, the V8 fast-path
  experiment, the `LOAD_ATTR` prototype and NSJSON/NDJSON comparisons are all
  documented, including where they lose.
* [Audit, publication order and what would have to be true before filing upstream](docs/AUDYT_I_PUBLIKACJA.md)

</details>

[Stan prac](docs/STATUS.md) · [Plan i budżet eksperymentów](docs/PLAN.md) · [Audyt i plan publikacji](docs/AUDYT_I_PUBLIKACJA.md) · [Recenzja](REVIEW.md) · [Plan dla V8](docs/V8_JSON_PLAN.md) · [Odtworzenie pomiarów](deliverables/REPRODUKCJA.md) · [Pierwszy raport](deliverables/RAPORT.md) · [GitHub Actions](https://github.com/peteraangelic-pixel/CPython-json/actions)

## Audyt rdzenia CPythona

[Wnioski i plan eksperymentów](docs/CPYTHON_CORE_AUDIT.md) · [Kod pomiarów, surowe profile i CSV](experiments/cpython-core/) · [Porównanie GCC 14 i 15 dla JSON](https://github.com/peteraangelic-pixel/CPython-json/blob/7a4eaad70656803dcf052e5972f09765837f362f/docs/SCANNER_COMPILERS.md)

[Wyniki dekodera JSON z gałęzi arena przy PGO i LTO](results/actions/51539136585/README.md) · [Porównanie wersji V8 i szybkiej ścieżki serializacji](results/v8/fast-path/README.md) · [Wspólny przegląd prac obu agentów](docs/ARENA_REVIEW.md)

## Co działa

- [Wersja 2 łatki skanera](deliverables/cpython-json-v2.patch) (oraz [wersja 3](deliverables/cpython-json-v3.patch) z blokiem NEON dla AArch64) używa jawnego bloku SSE2 16 B i przenośnego SWAR 8 B, wskazuje bajt przez `ctz`, obejmuje klucze i fragmenty po ucieczce oraz nie zmienia ścieżek 2‑ i 4‑bajtowych. W CI na GCC 15.2: **+42,93%** długiego ASCII i **+44,66%** mieszanych długości bez PGO, gdy baza jest już wektoryzowana 32‑bajtowo ([`51704480481`](results/actions/51704480481/)), oraz **+89,95%** i **+81,29%** z PGO i LTO ([`51704492249`](results/actions/51704492249/)) — w obu 12/12 wygranych i 30 160 zgodnych wartości lub pozycji błędu. Lokalnie na GCC 12.2: **+82,6%** długiego ASCII, **+81,4%** Latin‑1, **+56,9%** wartości 0–256 B, **+33,3%** długich kluczy, **+7,3%** tekstu z ucieczkami, bez zmian na liczbach i szerokim Unicode. 153 728 porównań `scanstring` identycznych z kompilacją bazową i z implementacją w Pythonie. [Pomiary i granice](docs/SCANSTRING_SIMD.md) · [Benchmark samego skanera](deliverables/scanstring_bench.c) · [Kontrola zgodności](scripts/verify-scanstring.py)
- Eksperymentalna ścieżka dekodowania długich napisów ASCII i Latin‑1 skróciła czas o ok. 60% lokalnie pod GCC 14.2, a na runnerze z GCC 15.2 bez PGO wydłużyła go o 34–45%. W przebiegu GCC 15.2 z PGO i LTO skróciła czas długich napisów o ok. 77%, a mieszanych długości o ok. 58%. [Łatka do modułu JSON](deliverables/cpython-json.patch)
- Pomijanie budowy zbędnych ścieżek skróciło czas sprawdzania brakującego modułu o 16,77% w rozgrzanej kompilacji z PGO i LTO. Zwykły rozruch zmienił się o mniej niż 1% w tym przebiegu. [Łatka do importlib](deliverables/cpython-import.patch)
- Prototyp NDJSON porównuje domyślny alokator yyjson, wbudowaną pulę, bufor wielokrotnego użytku i simdjson DOM. Wynik zależy od procesora i danych. [Kod benchmarku](deliverables/ndjson_bench.cpp)

## Największe ryzyko i największa szansa

Kompilacja PGO i LTO — ta, której CPython używa do wydań — traci wektoryzację pętli skanera i dekoduje długie napisy do **8,3×** wolniej niż zwykłe `-O3` tego samego commita, przy 119 wierszach z `ymm` w deasemblacji bazy i zerze po włączeniu PGO. [Co jest zmierzone, a czego brakuje do zgłoszenia](docs/PGO_REGRESJA_JSON.md) · [Kolejność publikacji i ścieżki finansowania](docs/AUDYT_I_PUBLIKACJA.md)

## Sprawdzenie zapisanych wyników

```bash
cargo test --release --locked
cargo run --release --locked -- report results/rust/{cpython,paired}.json results/actions/51490867986/*.csv
```

Sam skaner JSON można sprawdzić bez budowania CPythona:

```bash
cc -O3 -o /tmp/scanstring_bench deliverables/scanstring_bench.c && /tmp/scanstring_bench
```

Rust przygotowuje dane, planuje kolejność prób, uruchamia procesy i analizuje wyniki. Rayon zrównolegla niezależne zadania. Czasy konkurujących wariantów mierzymy po kolei. [Minimalny kod wykonywany przez CPythona](scripts/worker.py) wywołuje jego prawdziwe API. Narzędzia korzystają z liczby dostępnych procesorów, a `RAYON_NUM_THREADS` pozwala ograniczyć pulę.

W zakładce Actions można ręcznie uruchomić **CPython correctness** lub **Rust and NDJSON**. Każdy przebieg pomiarowy zapisuje surowe próbki jako artefakt. Wyniki lokalne w katalogu [results/rust](results/rust) pochodzą z nowszego sterownika. [Pierwszy commit](https://github.com/peteraangelic-pixel/CPython-json/tree/25adda29f86e45006cc09310f3f286bafeab76ff) zachowuje wersję historyczną wraz z kodem w Pythonie.
