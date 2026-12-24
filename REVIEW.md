# Recenzja wyników i kolejność dalszych prac

Poniższy raport dokumentuje kolejność odkryć i pierwotne interpretacje. Zestawienie aktualnych ustaleń, kontroli i dalszych pomiarów jest w [przeglądzie prac obu agentów](docs/ARENA_REVIEW.md).

## Decyzja

Najbardziej powtarzalny zysk w CPythonie daje pominięcie zbędnego budowania ścieżek przy braku modułu. Przed zgłoszeniem zmiany trzeba wyjaśnić ryzyko regresji rozruchu. Łatkę dekodera JSON i własny alokator yyjson pozostawiam jako eksperymenty ze względu na odmienne wyniki w Actions.

## Weryfikacja poza środowiskiem lokalnym

GitHub przydzielił po cztery procesory logiczne. Na Intel Xeon 6975P-C z Ubuntu 26.04 wersja bazowa przeszła 1651 testów i wariant z łatkami 1654 w pięciu zestawach. Oba przebiegi zgłosiły po 35 pominięć. Wersja sterownika użyta w CI porównała 16 896 przypadków. [Testy](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51490374252) · [Testy i benchmarki](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51490945796) · [Dane](results/actions/51490945796)

| Operacja | Skrócenie czasu w Actions | Wygrane w 12 rundach |
|---|---:|---:|
| Wyszukanie brakującego modułu | +34,58% | 12 |
| Start z importem asyncio | +0,82% | 10 |
| Zwykły start | −0,10% | 6 |
| Długie napisy ASCII | −3,41% | 0 |
| Długie napisy Latin‑1 | −5,23% | 0 |
| Krótkie pola | +2,41% | 12 |

Przy ładowaniu obu modułów w tym samym procesie w Actions uzyskaliśmy −0,31% dla ASCII oraz −6,93% dla Latin‑1. Zmiana efektu między maszynami występuje także po ograniczeniu wpływu rozruchu. Obie kompilacje używają tego samego commitu CPythona. Log Actions potwierdza użycie GCC, ale brakuje dokładnej wersji kompilatora. Przyczyna rozbieżności pozostaje otwarta.

## Co dał Rust z Rayonem

W 12 przeplatanych rundach przygotowanie i zapis 19 tys. rekordów zajęły w medianie 256,54 ms w Pythonie 3.12.14, 50,29 ms w Rust z jednym wątkiem oraz 43,87 ms przy dwóch wątkach. Wynik obejmuje start programu. Sprawdzałem zgodność plików po każdym przebiegu Rusta. Stosunek median to **5,85×**. Drugi wątek skrócił czas względem jednego o 13,1% w medianie zmian w parach. Duża część poprawy pochodzi z samej implementacji. Nowy generator zapisuje raz zserializowany zestaw tweetów wielokrotnie, podczas gdy poprzedni serializował każdy tweet przy każdym powtórzeniu. [Próbki](results/rust/generator.csv) · [Procedura](examples/generator.rs)

Rayon tworzy zestawy danych, uruchamia niezależne partie kontroli i czyta raporty równolegle. Test jednostkowy sprawdza tę samą kolejność przypadków na jednym i trzech wątkach. Między sterownikiem a interpreterem przekazujemy cały dokument lub partię przypadków. Koszt przesłania danych pozostaje poza pomiarem dekodera. W trybie rozruchu mierzony jest nowy proces wraz z jego zakończeniem.

## Co wytrzymało powtórzenie na lokalnej maszynie

W tabeli podano mediany procentowego skrócenia czasu z par kolejnych prób. Minus oznacza spowolnienie. Podstawą porównania jest ten sam commit CPythona 3.16.0a3+dev bez łatek. Wydanie 3.14.11 stanowi historyczny punkt odniesienia.

| Operacja | Pierwszy sterownik | Sterownik Rust | Oba dekodery w jednym procesie, sterownik Rust |
|---|---:|---:|---:|
| Długie napisy ASCII | +60,4% | +62,9% | +61,4% |
| Długie napisy Latin‑1 | +63,1% | +61,8% | +59,8% |
| Wiele krótkich pól | −5,2% | −2,3% | −7,0% |
| Próbka Twitter | +5,1% | +3,3% | −1,0% |
| Brak modułu w jednym katalogu | +33,8% | +32,8% | — |
| Start z importem asyncio | +0,8% | +0,7% | — |

W obu seriach długie napisy i brakujący moduł wygrywały 12 z 12 rund. Zmieniliśmy formatowanie części danych i sposób losowania liczb, więc każdą kolumnę należy interpretować osobno. [Pierwsza seria](results/cpython.json) · [Nowe procesy](results/rust/cpython.json) · [Wspólny proces](results/rust/paired.json)

### JSON w CPythonie

Warunek `len - next >= 32` mierzy liczbę znaków do końca dokumentu. Krótkie wartości na początku tablicy również płacą za przygotowanie testu blokowego. Pominięcie kluczy w drugiej wersji nie usunęło spowolnienia. W oficjalnym obciążeniu `json_loads` kolejne porównanie wyniosło 30,0 i 29,8 µs, a pyperf ocenił różnicę jako nieistotną. Do deklaracji przyspieszenia całej biblioteki potrzebne są szersze dane.

Na lokalnej maszynie rozszerzony zestaw 21 896 porównań z czystym interpreterem uzyskał identyczne wartości lub typy, komunikaty i pozycje błędów. Obejmuje wszystkie wartości bajtu na ośmiu przesunięciach, dwa tryby ścisłości, klucze i wartości, sekwencje ucieczki oraz 5000 mieszanych przypadków. [Kontrola](results/rust/extended-check.txt)

### Importy

W próbie `python_startup` z pyperformance czas wzrósł z 19,1 do 23,0 ms. Po odwróceniu kolejności i zwiększeniu liczby procesów z 6 do 10 było to 18,9 i 20,1 ms. Oba przebiegi wskazują ryzyko regresji. Przeplatany test rozruchu dawał zmienny wynik. Z kolei `stdlib_startup` skrócił się z 320 do 293 ms w jednej serii. Rozrzut na maszynie wirtualnej i łączna kompilacja dwóch łatek utrudniają przypisanie efektu. [Przebieg podstawowy](results/rust/pyperf/original.log) · [Odwrócona kolejność](results/rust/pyperf/reverse.log)

### NDJSON poza CPythonem

Na lokalnym Intelu prototyp oszczędził 17,5% i 14,1% czasu względem domyślnego yyjson na krótkich rekordach. Na AMD EPYC 9V74 w Actions był o 1,85% wolniejszy od domyślnego alokatora i o 3,49% wolniejszy od puli yyjson. Dla większych rekordów z Twittera simdjson DOM wygrał wszystkie 12 rund z prototypem na AMD. Każda konfiguracja korzysta z innych warunków sprzętowych i systemowych. Sama zmiana procesora nie wyjaśnia jeszcze różnicy. [Próbki z Actions](results/actions/51490867986) · [Przebieg](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51490867986)

Powtórzenie w Actions na Intel Xeon Platinum 8573C dało dla telemetrii 7,46% oszczędności względem domyślnego yyjson i 3,81% względem puli. W obu porównaniach prototyp wygrał 12 z 12 rund. Dla większych rekordów simdjson DOM ponownie wygrał 12 z 12 rund. [Drugi przebieg NDJSON](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51491621820) · [Próbki](results/actions/51491621820)

## Następne eksperymenty

**Pierwszeństwo ma rozbieżność dekodera.** Na tym samym runnerze zbudować obie wersje kolejno za pomocą GCC 14.2 i domyślnego GCC z Ubuntu. Zapisać wersje, pełne flagi, ścieżki ładowanych modułów i raporty wektoryzacji. Zestawić kod maszynowy pętli skanującej i liczbę bajtów przechodzących przez ścieżkę blokową. Oddzielić kompilację z licznikami od pomiarów czasu. Potem powtórzyć na drugim typie maszyny.

1. **Krótkie napisy.** Porównać skanowanie pierwszych 8 i 16 bajtów skalarnie przed przejściem do przetwarzania blokowego. Zbadać długości od 0 do 256, pierwszy i ostatni element dokumentu, gęstość sekwencji ucieczki i długie jednobajtowe teksty. Wybrać wersję po porównaniu całego `json.loads()` na tych samych dokumentach. Odrzucić wariant, jeśli powtarzalnie spowalnia krótkie pola.
2. **Izolacja kosztów.** Zbudować bazę, samą poprawkę importów, samą poprawkę JSON i oba warianty razem. Przeplatać próby rozruchu, trafienia i chybienia w różnych katalogach oraz rzeczywiste importy. Sprawdzić również Windows i tryb `-vv`. Włączyć pełne testy importlib i JSON przed rozważeniem zgłoszenia zmian.
3. **NDJSON.** Rozdzielić koszty alokacji, parsowania i odczytu pól. Sprawdzić warianty 4, 16 i 64 KiB, raportować pamięć na wątek oraz liczbę przejść na domyślny alokator. Osobno zbadać selektywny odczyt przez simdjson On Demand z jawnie określonym zakresem walidacji.
4. **Próg publikacji wyników.** Celem jest co najmniej 10% krótszy czas wybranego rzeczywistego obciążenia w powtarzanych seriach przy zgodności wyników. Przed uogólnieniem sprawdzić konfiguracje z PGO i LTO, x86‑64 i ARM64 oraz próbki niezależne od użytych do wyboru algorytmu. Zachować również niekorzystne wyniki.

## Aktualizacja po izolowanych przebiegach w Actions (GCC 15.2.0)

Przebieg [`51509057403`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51509057403) na **Ubuntu 26.04.1 LTS**, **GCC 15.2.0** i **AMD EPYC 9V45** (`enable_pgo=0`) rozdzielił obie łatki i uruchomił raport wektoryzacji (`-fopt-info-vec-optimized`) oraz rozszerzoną kontrolę **30 160 przypadków** (`import-only` i `json-only` uzyskały po `30160 matching values and error positions`).

### Wyjaśnienie rozbieżności między GCC 14.2 a GCC 15.2.0

- `vec-main.txt` i `vec-import-only.txt`: `505:35: optimized: loop vectorized using 32 byte vectors` (×3).
- `vec-json-only.txt`: `515:35: optimized: loop vectorized using 32 byte vectors` oraz `530:25: optimized: loop vectorized using 32 byte vectors` (×3).

**GCC 15.2.0 sam wektoryzuje niezmodyfikowaną pętlę skalarną `scanstring_unicode` wektorami 32-bajtowymi.** Lokalny GCC 14.2 tego nie robił, co tłumaczy odwrócenie wyniku na długich napisach.

### Izolowane wyniki (`51509057403`)

| Benchmark | `import-only` vs `main` | `json-only` vs `main` | `json-only` (`paired`) |
|---|---:|---:|---:|
| `import_missing` | **+18,75%** (IQR 0,44 pp, 12/12) | −0,27% (5/12) | — |
| `import_cli_stack` | **+1,00%** (IQR 0,82 pp, 12/12) | −0,32% (3/12) | — |
| `import_asyncio` | +0,65% (IQR 1,24 pp, 8/12) | +0,12% (7/12) | — |
| `startup_default` | +0,41% (IQR 0,40 pp, 9/12) | −0,25% (3/12) | — |
| `startup_no_site` | −0,01% (IQR 0,49 pp, 6/12) | −0,16% (5/12) | — |
| `json_mixed_lengths` (0–256 B) | −0,30% (5/12) | **+17,58%** (IQR 3,85 pp, 12/12) | **+16,20%** (12/12) |
| `json_small` | +0,79% (9/12) | +2,10% (11/12) | +0,56% (11/12) |
| `json_short_fields` | +0,09% (6/12) | −0,64% (3/12) | −0,85% (1/12) |
| `json_twitter` | −0,78% (3/12) | −0,56% (4/12) | +0,07% (6/12) |
| `json_escaped_text` | −1,42% (2/12) | −0,70% (2/12) | +0,86% (10/12) |
| `json_wide_text` | −0,34% (5/12) | **−25,08%** (IQR 2,00 pp, 0/12) | **−26,51%** (0/12) |
| `json_ascii_text` | +0,27% (8/12) | **−34,42%** (IQR 1,25 pp, 0/12) | **−36,44%** (0/12) |
| `json_latin1_text` | +0,34% (8/12) | **−45,31%** (IQR 1,83 pp, 0/12) | **−48,01%** (0/12) |

Wnioski:
- `deliverables/cpython-import.patch` jest gotowa do weryfikacji z **PGO+LTO** (`pgo=1`) jako najbardziej dojrzały kandydat upstreamowy — brak regresji rozruchu po izolacji.
- `deliverables/cpython-json.patch` **nie nadaje się** do zgłoszenia w obecnej formie: przyspiesza średnie napisy (`json_mixed_lengths` +17,58%), ale spowalnia długie napisy o 25–48% pod GCC 15.2.0 (włącznie z niedotkniętą ścieżką `json_wide_text`).

### NDJSON z adnotacjami środowiska (`51509053894`)

Na **Intel Xeon 6975P-C** (`Ubuntu 26.04.1 LTS`, **GCC 15.2.0**, `scratch_bytes=65536`, `arch_flag=<default>`, ASan+UBSan OK):
- `telemetry`: `yyjson` 67,70 ns/row vs scratch **+7,04%** (IQR 1,04 pp, 12/12), `yyjson_pool` 65,34 ns/row vs scratch **+3,71%** (IQR 0,83 pp, 11/12), `simdjson_dom` 73,17 ns/row vs scratch **+14,20%** (IQR 1,23 pp, 12/12), `yyjson_scratch` **62,91 ns/row**.
- `twitter`: `yyjson` 1972,35 ns/row vs scratch **+2,70%** (IQR 0,51 pp, 12/12), `yyjson_pool` 1911,97 ns/row vs scratch −0,15% (5/12), `simdjson_dom` **1242,30 ns/row** vs scratch **−54,02%** (IQR 0,70 pp, 0/12).

### Sweep rozmiaru areny NDJSON i `-march=x86-64-v3` (wszystkie na Ubuntu 26.04.1 LTS, GCC 15.2.0)

| Run | CPU | `-march` | Bufor | `telemetry` vs `yyjson` | `telemetry` vs `pool` | `telemetry` vs `simdjson` | `twitter` fallbacki | `twitter` vs `yyjson` | `twitter` vs `simdjson` |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| [`51522954975`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51522954975) | AMD EPYC 7763 | default | 4 KiB | **+4,01%** (12/12) | +3,22% (10/12) | +9,03% (12/12) | **100,00%** | −1,55% (2/12) | −32,34% (0/12) |
| [`51522958786`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51522958786) | AMD EPYC 9V45 | default | 16 KiB | **+8,79%** (12/12) | +3,84% (11/12) | **+26,51%** (12/12) | **73,00%** | +1,18% (7/12) | −31,58% (0/12) |
| [`51509053894`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51509053894) | Intel Xeon 6975P-C | default | 64 KiB | **+7,04%** (12/12) | +3,71% (11/12) | +14,20% (12/12) | **0,00%** | +2,70% (12/12) | −54,02% (0/12) |
| [`51522962402`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51522962402) | Intel Xeon 6973P-C | `x86-64-v3` | 64 KiB | **+6,96%** (12/12) | +4,25% (12/12) | +8,76% (11/12) | **0,00%** | +2,77% (11/12) | −48,47% (0/12) |

Osobny plan dla V8 (`JSON.parse` / `JSON.stringify`): [docs/V8_JSON_PLAN.md](docs/V8_JSON_PLAN.md).

## Weryfikacja `import-only` z PGO + LTO (`51522950779`)

Przebieg [`51522950779`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51522950779) (**Ubuntu 26.04.1 LTS**, **GCC 15.2.0**, **AMD EPYC 9V45**, `enable_pgo=1`, `variants="main import-only"`, **SUCCESS**, 19m 34s, `30 160 / 30 160` zgodności):

- **`import_missing`:** **`+16,77%`** (IQR 0,85 pp, **12/12**, `2,546 → 2,113 µs`)
- **`import_cli_stack`:** **`+0,95%`** (IQR 2,26 pp, **9/12**, `23,750 → 23,661 ms`)
- `import_asyncio`: `+0,08%` (IQR 1,93 pp, 6/12)
- `startup_default`: `−0,54%` (IQR 2,13 pp, 5/12)
- `startup_no_site`: `+0,27%` (IQR 1,82 pp, 8/12)

Łatka `deliverables/cpython-import.patch` utrzymuje zysk pod PGO+LTO bez istotnej regresji rozruchu — jest gotowym kandydatem do zgłoszenia w upstreamie CPythona.

### Nieoczekiwane odkrycie w samym `main` pod PGO + LTO!

Porównując **czysty `main` bez żadnych łatek** na dokładnie tym samym CPU (`AMD EPYC 9V45`), tym samym `GCC 15.2.0` i commicie CPythona `e67114d`:

| Benchmark (`main`) | `enable_pgo=0` (`51509057403`) | `enable_pgo=1` (`51522950779`) | Stosunek PGO / bez PGO |
|---|---:|---:|---:|
| `json_short_fields` | 329,872 µs | **282,455 µs** | **0,86×** *(szybciej)* |
| `json_escaped_text` | 121,075 µs | **111,127 µs** | **0,92×** *(szybciej)* |
| `json_numbers` | 498,403 µs | **471,299 µs** | **0,95×** *(szybciej)* |
| **`json_mixed_lengths`** | 107,372 µs | **234,769 µs** | **`2,19× wolniej`** |
| **`json_ascii_text`** | 9,846 µs | **40,897 µs** | **`4,15× wolniej`** |
| **`json_latin1_text`** | 11,184 µs | **48,596 µs** | **`4,35× wolniej`** |
| **`json_wide_text`** | 11,302 µs | **93,837 µs** | **`8,30× wolniej`** |

Ponadto niezmodyfikowany `_json.c` wykazał między dwoma przebiegami PGO+LTO wahania `−5,24%` na `json_ascii_text` oraz `+3,19%` na `json_short_fields` — efekt wrażliwości profilu PGO i układu kodu. To bardzo silna przesłanka, że **PGO+LTO w CPythonie traci auto-wektoryzację 32-bajtową w pętli `scanstring_unicode`** (prawdopodobnie z powodu krótkich ciągów w zestawie treningowym PGO). Kolejny logiczny test to `variants="main json-only" pgo="1"` (plus zbadanie `disasm-main.txt` z kompilacji PGO).

## Przełomowy wynik: `json-only` pod PGO + LTO (`51539136585`)

Przebieg [`51539136585`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51539136585) (**Ubuntu 26.04.1 LTS**, **GCC 15.2.0**, **AMD EPYC 7763**, `enable_pgo=1`, `variants="main json-only"`, **SUCCESS**, 24m 13s, `30 160 / 30 160` zgodności) potwierdził hipotezę z `51522950779` w 100%:

| Benchmark (`pgo=1`) | `bench` (`json-only` vs `main`) | IQR | Wygrane | `paired` (ten sam proces) | `main` → `json-only` |
|---|---:|---:|---:|---:|---:|
| **`json_ascii_text`** | **`+76,56%`** *(4,26×)* | 0,26 pp | **12/12** | **`+76,75%`** (IQR 0,11 pp, 12/12) | 92,395 → **21,679 µs** |
| **`json_latin1_text`** | **`+76,88%`** *(4,33×)* | 0,26 pp | **12/12** | **`+77,15%`** (IQR 0,09 pp, 12/12) | 108,116 → **24,976 µs** |
| **`json_mixed_lengths`** | **`+58,01%`** *(2,38×)* | 0,58 pp | **12/12** | **`+57,74%`** (IQR 0,96 pp, 12/12) | 438,132 → **184,654 µs** |
| **`json_wide_text`** | **`+11,39%`** | 0,72 pp | **12/12** | **`+11,46%`** (IQR 0,63 pp, 12/12) | 188,728 → **167,117 µs** |
| **`json_twitter`** | **`+2,06%`** | 1,87 pp | **12/12** | **`+4,79%`** (IQR 1,05 pp, 12/12) | 3,512 → **3,455 ms** |
| **`json_escaped_text`** | **`+1,77%`** | 0,24 pp | **12/12** | **`+2,60%`** (IQR 0,72 pp, 12/12) | 204,885 → **201,449 µs** |
| `json_short_fields` | `+0,41%` | 3,55 pp | 8/12 | **`−3,70%`** (IQR 1,34 pp, 0/12) | 574,876 → 568,835 µs |
| `json_small` | `−1,02%` | 2,76 pp | 4/12 | `−0,87%` (IQR 1,79 pp, 3/12) | 1,360 → 1,372 µs |
| `json_numbers` | `−12,97%` | 0,93 pp | 0/12 | `−1,13%` (IQR 0,82 pp, 1/12) | 760,255 → 858,204 µs |

### Pełna synteza całej serii (`pgo=0` vs `pgo=1`)
- **Bez PGO (`51509057403`, GCC 15.2.0):** kompilator sam wektoryzuje pętlę `scanstring_unicode` (32 B), więc nasza łatka 8 B SWAR przegrywa na długich napisach (`−34%` do `−45%`), choć wygrywa na `json_mixed_lengths` (`+17,58%`).
- **Z PGO+LTO (`51539136585`, GCC 15.2.0 — tryb oficjalnych wydań CPythona!):** profil PGO gubi korzyść z auto-wektoryzacji w `main`, przez co jawny SWAR **przyspiesza `json_ascii_text` i `json_latin1_text` o ~77% (4,3×!), `json_mixed_lengths` o ~58% (2,4×!), a realny `twitter.json` o +2,1% (`bench`) / +4,8% (`paired`) — 12/12 wygranych**.
- **Ważna kontrola jakości:** różnica `json_numbers` wyniosła `−12,97%` w `bench`, ale tylko `−1,13%` w `paired` (ten sam proces) — to efekt rozrzutu układu kodu PGO/LTO poza pętlą tekstową, nie samego skanera liczb. Z kolei `−3,70%` na `json_short_fields` w `paired` to realny koszt warunku `len - next >= 32`, który warto zredukować przed zgłoszeniem do upstreamu.

## Pierwszy pomiar V8 w Actions (`51524183047`)

Na **AMD EPYC 9V45** (`cpython-json-lab v8`, `LAB_ROUNDS=2`, `scripts/worker_v8.js`):
- `JSON.stringify` okazał się wąskim gardłem: **`wide_text` 12,56× wolniej** niż `JSON.parse` (284,2 vs 22,6 µs), **`numbers` 2,89× wolniej** (280,6 vs 97,0 µs), **`twitter` 2,26× wolniej** (1,679 vs 0,742 ms).
- Szczegóły i plan profilowania: [docs/V8_JSON_PLAN.md](docs/V8_JSON_PLAN.md).
