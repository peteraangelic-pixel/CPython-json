# Plan eksperymentów z JSON w V8 (JavaScript)

Ten dokument porządkuje realne szanse optymalizacji `JSON.parse` w V8 na tle wyników z CPythona i `yyjson`/`simdjson`.

## Punkt odniesienia z lokalnego sandboxa

Pomiar orientacyjny (rozgrzewka + pętla ≥75 ms, pojedyncza maszyna Intel Xeon 2.60 GHz, nieporównywalny bezwzględnie z maszynami z `results/rust/` i GitHub Actions):

- **Środowisko:** Node `v22.22.3`, V8 `12.4.254.21-node.56`
- **Korpusy:** te same kształty co `src/data.rs` (w tym `twitter.json` 631 515 B)

| Przypadek | Czas | Rozmiar | Przepustowość |
|---|---:|---:|---:|
| `json_small` | 0,61 µs | 52 B | 84,7 MB/s |
| `json_short_fields` | 354,85 µs | 66 091 B | **186,3 MB/s** |
| `json_numbers` | 415,80 µs | 77 064 B | **185,3 MB/s** |
| `json_twitter` | 1 565,64 µs | 631 515 B | **403,4 MB/s** |
| `json_escaped_text` | 84,73 µs | 57 366 B | 677,1 MB/s |
| `json_mixed_lengths` | 222,66 µs | 336 851 B | 1 512,9 MB/s |
| `json_wide_text` | 58,99 µs | 112 211 B | 1 902,3 MB/s |
| `json_ascii_text` | 33,13 µs | 68 461 B | **2 066,5 MB/s** |
| `json_latin1_text` | 38,68 µs | 96 811 B | **2 502,7 MB/s** |

## Wniosek architektoniczny

W V8 **skanowanie długich czystych napisów już działa z prędkością 1,9–2,5 GB/s**. Przenoszenie pomysłu 8-bajtowego skanera SWAR z CPythona do V8 nie da tam 10% przyspieszenia na rzeczywistych danych.

Prawdziwe wąskie gardła V8 (5–13× wolniejsze na bajt!) to:

1. **Małe obiekty i pola (`json_short_fields`: 186 MB/s, `json_twitter`: 403 MB/s)** — alokacja obiektów, przejścia Map (Hidden Classes), deduplikacja/internalizacja kluczy i budowa tablic właściwości.
2. **Parsowanie liczb zmiennoprzecinkowych (`json_numbers`: 185 MB/s)** — konwersja dziesiętna → `double` (ścieżka szybka vs ogólna, liczby krótkie i `Smi` vs `HeapNumber`).
3. **Napisy z sekwencjami ucieczki (`json_escaped_text`: 677 MB/s)** — prawie 3,7× wolniej niż czysty Latin-1 z powodu materializacji i kopiowania fragmentów.
4. **Ścieżka `JSON.stringify` i reviver/replacer** — częsta w aplikacjach JS, a zupełnie nieobjęta obecnym laboratorium.

## Jak włączyć V8 do tego samego laboratorium w Rust + Rayon

1. **Minimalny worker JS** (`scripts/worker_v8.js`) wywoływany z `cpython-json-lab` (np. `node` albo zbudowane `d8` z przypiętego commitu V8), mierzący wyłącznie `JSON.parse` / `JSON.stringify` na dokładnie tych samych dokumentach co `src/data.rs`.
2. **Ta sama metodologia**: przeplatane rundy (AB/BA), rozgrzewka, porównanie w parach, zapis metadanych (`v8` version, CPU, flagi kompilacji, wersja kompilatora), mediana + IQR + liczba wygranych.
3. **Izolacja przed zgłoszeniem poprawki**:
   - **Krok 1 (najpierw):** domknąć rozbieżność CPythona z Actions (uruchomić `CPython correctness` z `CAPTURE_VEC_REPORT=1` i `variants="main import-only json-only"`).
   - **Krok 2 (realna szansa na PR w CPythonie):** zweryfikować `import-only` z PGO+LTO (`pgo=1`), a także na Windows i macOS.
   - **Krok 3 (nowy tor V8):** zacząć od profilowania `json_short_fields`, `json_numbers` i `json_twitter` w `d8` (`--prof` / `perf record`), zanim napisze się pierwszą linijkę łatki do `src/json/json-parser.cc`.

## Realny próg sukcesu

V8 jest intensywnie optymalizowane przez dedykowany zespół Google od ponad dekady, więc stabilne **2–5% przyspieszenia** na reprezentatywnym zbiorze (z potwierdzonymi testami zgodności Test262/mjsunit i brakiem regresji pamięci) to już duży sukces upstreamowy. Cel **10%+** warto traktować dla konkretnej, wąskiej ścieżki (np. określonego typu danych lub parsera NDJSON po stronie natywnej).
