# Regresja dekodera JSON w kompilacji PGO i LTO

Ten dokument zbiera najmocniejszy i najbardziej ryzykowny wynik projektu: w konfiguracji,
której CPython używa do wydań, `json.loads()` długich napisów jest kilka razy wolniejsze
niż w zwykłej kompilacji tego samego commita. Wynik jest dobrze udokumentowany w Actions,
ale **nie jest jeszcze gotowy do zgłoszenia upstreamowi** — brakuje jednego pomiaru
i jednego rozstrzygnięcia. Poniżej: co wiadomo, czego brakuje, jak to domknąć i gotowy
szkic zgłoszenia po angielsku.

## Co jest zmierzone

Przebieg [`51605568976`](../results/actions/51605568976/) — **jedno zadanie Actions,
jeden runner** (Intel Xeon Platinum 8573C), GCC 15.2.0, wspólny cel `x86-64-v3`,
ten sam trening PGO, pomiary przypięte do jednego CPU, 12 rund w zrównoważonej
kolejności, 30 160 zgodnych wartości lub pozycji błędu w każdym porównaniu:

| Korpus (baza, ten sam commit) | bez PGO i LTO | tylko LTO | tylko PGO | PGO + LTO |
| --- | ---: | ---: | ---: | ---: |
| długie ASCII | 17,390 µs | 17,318 µs | 68,329 µs (**3,93×**) | 145,133 µs (**8,34×**) |
| długie Latin-1 | 19,905 µs | 19,969 µs | 83,236 µs (**4,18×**) | 114,612 µs (**5,76×**) |
| szerokie Unicode | 23,454 µs | 23,439 µs | 165,123 µs (**7,04×**) | 187,820 µs (**8,01×**) |
| mieszane długości | 254,280 µs | 249,368 µs | 363,371 µs | 521,269 µs (**2,05×**) |
| liczby | 780,212 µs | 777,061 µs | 630,923 µs (0,81×) | 668,953 µs (0,86×) |
| krótkie pola | 596,850 µs | 568,377 µs | 435,905 µs (**0,73×**) | 448,432 µs (**0,75×**) |
| Twitter | 3,128 ms | 3,042 ms | 3,105 ms | 3,190 ms (1,02×) |

Deasemblacja **załadowanego** modułu `_json`: w `scanstring_unicode` i jego części `.cold`
liczba wierszy z rejestrami `ymm`/`zmm` wynosi 119, 119, 0 i 0 — w kolejności kolumn.
Czyli: baza i samo LTO mają wektoryzację 32-bajtową, obie kompilacje z PGO nie mają jej
wcale. Przebieg [`51612845344`](../results/actions/51612845344/) odtworzył efekt w samym
module: bez profilu pętla dostała wektory 32-bajtowe, z profilem GCC zgłosił
„unsupported control flow”, a czasy długiego ASCII i szerokiego Unicode pogorszyły się
3,53× i 6,18×. Sama flaga `-fno-semantic-interposition` zmieniła te dwa czasy o mniej
niż 1%.

## Co to znaczy

`--enable-optimizations` włącza `-fprofile-use -fprofile-correction`, a w wydaniach
dochodzi LTO. Profil treningowy CPythona to `-m test --pgo`: dużo krótkich napisów,
niewiele długich wartości JSON. Wynik sugeruje, że profil przekonuje wektoryzator GCC,
że pętla nie jest tego warta, i dekoder traci 32-bajtowy blok, który zwykły `-O3`
generuje sam. Efekt jest **czysto konfiguracyjny**: źródła są identyczne, a użytkownik
oficjalnej binarki dostaje `json.loads()` do ośmiu razy wolniejsze na długich napisach
niż ktoś, kto zbuduje ten sam commit bez PGO.

Zasięg: każdy, kto dekoduje JSON z długimi napisami — logi, telemetria, odpowiedzi API,
potoki danych i modele. To nie jest „mikrobenchmark bez znaczenia”: to ta sama ścieżka
`scanstring_unicode`, którą przechodzi każdy napis w każdym dokumencie.

## Czego brakuje, żeby to zgłosić

1. **Rozdzielenia PGO od LTO i od flagi.** Tabela wyżej robi to na czasach. Brakuje
   tego samego dla kodu maszynowego: `-fprofile-use` bez LTO i z LTO, każdy z własną
   deasemblacją, w jednym zadaniu. Wzorzec `pgo00|pgo10|pgo01|pgo11` już istnieje
   w `scripts/build-cpython.sh`.
2. **Sprawdzenia, która flaga decyduje.** `--enable-optimizations` dodaje nie tylko
   profil, ale i `-fno-semantic-interposition`. Częściowa izolacja
   ([`51612845344`](../results/actions/51612845344/)) wskazuje na profil, ale trzeba
   to powtórzyć z jawną listą flag z `Makefile` w artefakcie.
3. **Wersji kompilatora z wydania.** Wszystko powyżej to GCC 15.2.0. Oficjalne binarki
   dla Linuksa i macOS powstają innym kompilatorem, a Windows używa MSVC. Bez tego nie
   wiadomo, czy problem dotyczy wydań, czy tylko GCC 15.2. To pytanie numer jeden
   dla zgłoszenia i pierwsze, o które zapyta opiekun.
4. **Minimalnej reprodukcji.** Dwie kompilacje jeden po drugim na jednej maszynie plus
   `Modules/_json.c` i jeden dokument z 100 KB napisem. Plik
   [`deliverables/pgo_scanstr_repro.c`](../deliverables/pgo_scanstr_repro.c) odtwarza
   kształt pętli poza CPythonem; na GCC 12.2 z tej maszyny pętla nie jest wektoryzowana
   nawet bez profilu, więc reproducer trzeba uruchomić na GCC 15.
5. **Alternatywnej poprawki do pokazania** (częściowo gotowe: wersja 2 łatki dała
   [+89,95% długiego ASCII i +6,35% na Twitterze](../results/actions/51704492249/)
   w kompilacji PGO+LTO, 12/12 wygranych, 30 160 zgodnych przypadków). Zgłoszenie bez propozycji rozwiązania jest
   tańsze do odrzucenia. Kandydaci: (a) trening PGO z długimi napisami JSON
   (`PROFILE_TASK`), (b) jawna pętla blokowa z
   [`cpython-json-v2.patch`](../deliverables/cpython-json-v2.patch), która nie zależy od
   decyzji wektoryzatora, (c) zgłoszenie do GCC, jeśli decyzja okaże się błędna.

## Kolejność działań

| Krok | Co | Kryterium przejścia |
| --- | --- | --- |
| 1 | Jedno zadanie Actions: `pgo00 pgo10 pgo01 pgo11`, deasemblacja każdej kompilacji, `-fopt-info-vec-missed`, jeden runner, 12 rund | różnica > 2× utrzymuje się między pgo00 i pgo11 przy identycznych pozostałych flagach |
| 2 | To samo na Clangu (`CC=clang`) i na ARM64 (`macos-14`) | wiadomo, czy efekt jest GCC-specific |
| 3 | Pomiar `json-v2` w tej samej macierzy | wersja 2 nie przegrywa z bazą w żadnej z czterech konfiguracji |
| 4 | Zgłoszenie do CPython (szkic niżej) z linkiem do artefaktów i poprawką | issue otwarte; decyzja o PR po odpowiedzi opiekunów |
| 5 | Jeśli efekt nie jest GCC-specific: zgłoszenie do GCC z minimalnym testem | — |

## Szkic zgłoszenia (do wypełnienia po krokach 1–3)

> **Title:** `json.loads` on long strings is up to 8× slower in the `--enable-optimizations`
> build than in a plain build of the same commit
>
> **Summary.** On the same runner, same compiler (GCC 15.2.0) and same revision (e67114d),
> a `--enable-optimizations --with-lto` build decodes a document with a single long ASCII
> string 8.3× slower than a build with default flags (145.1 µs vs 17.4 µs per `json.loads`
> of an 80 KB document, median of 12 interleaved paired rounds, 12/12 wins, 30 160 value and
> error-position comparisons identical).
>
> **Diagnosis.** `objdump` of the loaded `_json` module shows 119 instruction lines using
> `ymm`/`zmm` registers inside `scanstring_unicode` in the plain build and 0 in both PGO
> builds. `-fopt-info-vec-missed` reports "unsupported control flow" for the loop when a
> profile is present. The vectorizer gives up on the loop that plain `-O3` vectorizes with
> 32-byte vectors, so the decoder falls back to the byte loop.
>
> **Impact.** Users of official builds pay this on every long JSON string; short fields and
> numbers are faster with PGO (0.75× and 0.86× respectively), so this is a per-workload
> trade-off that the profile currently gets wrong for text-heavy documents.
>
> **Reproducer.** Two builds of the same commit in one job plus the corpora from
> `scripts/worker.py`; see the artefact link.
>
> **Possible fixes.** (1) add long-string JSON documents to the PGO training set;
> (2) replace the scalar loop with an explicit block loop that does not depend on the
> vectorizer (patch attached, measured locally and in CI); (3) investigate on the GCC side.
>
> **Environment.** Ubuntu 26.04.1, GCC 15.2.0, x86-64-v3, AMD EPYC/Intel Xeon runner,
> one pinned logical CPU, 12 rounds, artefacts and raw samples attached.

## Czego nie twierdzimy

- Nie twierdzimy, że każdy użytkownik traci 8×. `twitter.json` w tej samej macierzy
  stracił 1,96%, a krótkie pola i liczby zyskały. Efekt dotyczy dokumentów z długimi
  napisami.
- Nie twierdzimy, że wersja 2 łatki naprawia przyczynę. Naprawia objaw w kodzie CPythona
  i jest niezależna od kompilatora; prawdziwa przyczyna leży w decyzji wektoryzatora.
- Nie twierdzimy, że efekt występuje na innych kompilatorach. To krok 2 powyżej.
