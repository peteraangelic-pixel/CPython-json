# Audyt projektu i plan publikacji

Dokument odpowiada na trzy pytania: co w tym repozytorium jest już mocne, co trzeba
poprawić, żeby dało się to pokazać światu bez wstydu, i jak z tego zrobić realną
korzyść — także pieniądze. Powstał po przejrzeniu wszystkich dokumentów, łatki
`deliverables/cpython-json.patch`, łatki `cpython-import.patch`, sterownika w Rust
i 13 przebiegów Actions, oraz po zbudowaniu CPython `e67114d` trzy razy lokalnie
(baza, łatka JSON w wersji 1, nowa wersja 2) i wykonaniu własnych pomiarów.

## 1. Co jest mocne

To nie jest repozytorium-amatorszczyzna i warto to podkreślać:

- **Rozdzielenie zmiennych.** Osobne warianty `import-only`, `json-only`,
  `pgo00|pgo10|pgo01|pgo11`, metadane kompilacji i deasemblacja **załadowanego**
  modułu. To poziom, którego większość „przyspieszyłem JSON o 60%” wpisów na blogach
  nie osiąga.
- **Statystyka.** Przeplatane rundy AB/BA, mediana zmian w parach, IQR, liczba
  wygranych, 12 rund, przypięty CPU. `json_numbers` (−12,97% w `bench`, −1,13%
  w `paired`) zostało poprawnie rozpoznane jako efekt układu kodu, nie skanera.
- **Wyniki ujemne są zapisane.** Alokator yyjson, szybka ścieżka w V8, prototyp
  `LOAD_ATTR`, rozruch po łatce importów. To buduje wiarygodność bardziej niż same
  sukcesy.
- **Zgodność.** 30 160 przypadków w CI, sanitizery dla NDJSON, pełne zestawy testów.
- **Higiena artefaktów.** SHA-256 archiwów, `environment.txt`, skrypty odtworzenia,
  konwencja `work/` poza repozytorium.

## 2. Co trzeba poprawić przed publikacją

### P0 — blokery

| Problem | Dlaczego to blokuje | Działanie |
| --- | --- | --- |
| **Brak pliku licencji** | Repozytorium publiczne bez licencji = „wszystkie prawa zastrzeżone”. Nikt nie może legalnie użyć łatki, wyników ani kodu w firmie. Żadna ścieżka komercyjna nie ruszy. | Dodać `LICENSE` (MIT dla narzędzi; łatki do CPython i tak idą na licencji PSF, więc zaznaczyć to w nagłówku). |
| **README miesza pomiary z różnych maszyn i przebiegów** | Pierwszy akapit podaje „ok. 60% lokalnie” i „34–45% na runnerze” bez tabeli; recenzent sprawdzi jedną liczbę, nie znajdzie źródła i straci zaufanie do całości. | Jedna kanoniczna tabela: korpus, baza, wariant, zmiana, wygrane, IQR, przebieg Actions, CPU, kompilator, PGO/LTO, data. Reszta linkowana, nie streszczana. |
| ~~Brak pomiaru wersji 2 łatki w trybie wydaniowym~~ | **Zrobione 25 grudnia:** [`pgo=0`](../results/actions/51704480481/) dało +42,93% długiego ASCII i +44,66% mieszanych przy bazie wektoryzowanej 32-bajtowo, [`pgo=1`](../results/actions/51704492249/) +89,95% i +81,29%; oba 12/12 i 30 160 zgodnych przypadków. | Zostało: Clang, Windows i NEON na ARM64 (workflow gotowy, wymaga pliku na gałęzi domyślnej). |
| **CLA i `Misc/NEWS.d`** | PR do CPythona bez podpisanego CLA i wpisu NEWS jest zamykany automatycznie. | Podpisać CLA (PSF) **przed** otwarciem PR; wpis NEWS dopisać do łatki, gdy będzie wynik z CI. |

### P1 — wiarygodność i zasięg

1. **Angielskie streszczenie na górze README** (10–15 linii) + link do polskich
   dokumentów. Dzisiaj cały odbiór poza Polską jest odcięty.
2. **Rozdzielić „zmierzone” od „hipotezy”** w każdym dokumencie. Przykład: tabela
   PGO/LTO w `docs/ARENA_REVIEW.md` zestawia przebieg `51509057403` (`pgo=0`)
   z `51522950779` (`pgo=1`) — to **dwa różne zadania**. Wniosek jest prawdopodobnie
   poprawny, ale dowodem jest dopiero macierz `51605568976` z jednego zadania i to
   ona powinna być cytowana jako źródło.
3. **Wersja 1 łatki JSON ma dwa realne defekty wydajności**, teraz zdiagnozowane:
   brak wskazania bajtu (`ctz`) i inlining, który psuł ścieżki 2-/4-bajtowe.
   Opis w [SCANSTRING_SIMD.md](SCANSTRING_SIMD.md). Wersja 2 usuwa oba.
4. **Windows i ARM64.** Łatka importów celowo omija Windows (`_MS_WINDOWS`), gdzie
   importy są najdroższe — to niewykorzystany zysk i wprost pytanie od recenzenta.
   Ścieżka NEON jest już w wersji 3 łatki JSON, ale musi przejść `arm64.yml` na
   `macos-14`; dopóki nie ma pomiaru na sprzęcie, nie jest dowodem.
5. **Jedno zdanie o zasięgu.** „Przyspieszenie JSON wpływa na miliardy urządzeń”
   jest prawdziwe co do dystrybucji, ale nie co do efektu: w tym samym CI
   `twitter.json` zyskał 2,06% / 4,79%, a długie napisy 76%. Uczciwe sformułowanie
   („do 4× na dokumentach z długimi napisami, 2–5% na rzeczywistym `twitter.json`”)
   jest **mocniejsze** niż zaokrąglenie w górę, bo nikt go nie podważy.

### P2 — porządek

- `docs/STATUS.md` ma już 14 punktów; warto trzymać 5 ostatnich i archiwizować resztę.
- Brak `CONTRIBUTING.md` i szablonu issue z polami: wersja, kompilator, PGO/LTO,
  korpus, przebieg Actions.
- Brak DOI (Zenodo) — łatwo dodać i podnosi cytowalność artefaktu.
- Brak badge'a CI w README.

## 3. Co dodałem w tym cyklu

| Plik | Rola |
| --- | --- |
| [`deliverables/cpython-json-v2.patch`](../deliverables/cpython-json-v2.patch) | Nowa wersja łatki: SSE2 16 B + `ctz`, przenośny SWAR 8 B, `Py_NO_INLINE`, klucze i fragmenty po ucieczce na szybkiej ścieżce, 4 nowe testy. Lokalnie: +82,6% długie ASCII, +81,4% Latin-1, +56,9% mieszane, +33,3% długie klucze, +7,3% ucieczki (wersja 1 miała tam −6,1%), brak regresji na liczbach i 4-bajtowym Unicode. |
| [`deliverables/cpython-json-v3.patch`](../deliverables/cpython-json-v3.patch) | Wersja 2 plus ścieżka AArch64/NEON (16 B, `vmaxvq_u8` + `ctz`). Na x86-64 identyczna z wersją 2; skompilowana skrośnie dla `aarch64` i `armv7`, do uruchomienia na sprzęcie przez [workflow ARM64](../.github/workflows/arm64.yml). |
| [`deliverables/scanstring_bench.c`](../deliverables/scanstring_bench.c) | Sam skaner bez budowania CPythona: 6 wariantów, pomiar GB/s i ns/wartość, fuzz 200 000 buforów. Pozwala sprawdzić twierdzenie o skanerze w sekundę. |
| [`deliverables/pgo_scanstr_repro.c`](../deliverables/pgo_scanstr_repro.c) | Minimalna reprodukcja kształtu pętli do sprawdzenia, czy PGO zabiera wektoryzację, na dowolnym kompilatorze. |
| [`scripts/verify-scanstring.py`](../scripts/verify-scanstring.py) | Fuzz `scanstring` C kontra implementacja w Pythonie + zrzut wyników do porównania dwóch kompilacji. 153 728 przypadków, 0 różnic. |
| [`docs/SCANSTRING_SIMD.md`](SCANSTRING_SIMD.md) | Opis wersji 2, pomiary, granice, co zostało do zrobienia. |
| [`docs/PGO_REGRESJA_JSON.md`](PGO_REGRESJA_JSON.md) | Najmocniejszy wynik projektu: co jest zmierzone, czego brakuje, gotowy szkic zgłoszenia po angielsku. |
| `scripts/build-cpython.sh` | Wariant `json-v2`, żeby CI mogło zmierzyć nową łatkę. |

## 4. Kolejność publikacji

Każdy krok ma sens tylko po poprzednim; publikowanie wyniku PGO przed krokiem 1
to zaproszenie do obalenia tezy w komentarzach.

1. **Domknąć pomiar PGO w jednym zadaniu** (`pgo00` vs `pgo11`, deasemblacja obu,
   `-fopt-info-vec-missed`). Jeśli różnica > 2× się utrzyma — mamy temat. *(Wzorzec
   `pgo??` istnieje w `scripts/build-cpython.sh`; brakuje jednego zadania z czterema
   kompilacjami i deasemblacją każdej.)*
2. ~~Zmierzyć wersję 2 łatki w czterech konfiguracjach~~ — **zrobione na x86-64**:
   bez PGO i z PGO, oba 12/12, 30 160 zgodnych przypadków. Do domknięcia: Clang i ARM64.
3. **Zgłoszenie do CPython** (szkic w `PGO_REGRESJA_JSON.md`, po angielsku, z linkiem
   do artefaktów). To najtańszy sposób na zasięg: opiekunowie `_json` i społeczność
   czytają takie wątki, a wynik dotyczy trybu wydań.
4. **PR z wersją 2** dopiero po odpowiedzi w issue — albo jako „poprawka objawu”,
   albo po ustaleniu, że lepszy jest trening PGO.
5. **Tekst na blogu** (angielski, 1200–1800 słów) z jedną tabelą i trzema wykresami:
   (a) cztery konfiguracje kompilacji, (b) wersja 1 vs 2, (c) wynik na `twitter.json`.
   Tytuł roboczy: *The Python release build is 8× slower at parsing long JSON strings*.
6. **Dopiero potem** produkt lub usługa (sekcja 5).

## 5. Pieniądze — cztery ścieżki, uczciwie

**Ścieżka A: reputacja → płatne zlecenia (najbardziej realna).**
CPython nie płaci za łatki. Płaci rynek za osobę, która potrafi zmierzyć i naprawić
wydajność. Zaakceptowany PR + tekst z odtwarzalnymi artefaktami to konkretny
argument w rozmowie o kontraktach na audyty wydajności (UE: 600–1500 EUR za dzień;
pierwsze zlecenie realnie 3–9 miesięcy po publikacji, nie wcześniej). To jedyna
ścieżka, która nie wymaga budowania produktu.

**Ścieżka B: „strażnik regresji PGO/LTO” jako usługa CI (największy potencjał,
najwięcej pracy).** Ten projekt ma unikalny element: wykrywa regresję, której zwykłe
benchmarki nie widzą, bo porównują jedną kompilację. Narzędzie „zbuduj dwa razy,
porównaj w parach, sprawdź wektoryzację, wyjdij z kodem błędu” da się sprzedawać
jako krok CI (rynek: CodSpeed, Nyrkiö, Bencher). Wyróżnik: diagnostyka PGO/LTO
i deasemblacji, której tam nie ma. MVP 4–8 tygodni; przychód dopiero po sprzedaży,
więc to zakład, nie plan.

**Ścieżka C: sponsoring i treści (najmniejsze kwoty).** GitHub Sponsors dla niszowego
repozytorium badawczego: dziesiątki EUR miesięcznie. Wystąpienie na PyCon PL/PyData
i kurs: głównie marketing dla ścieżki A.

**Ścieżka D: własna biblioteka JSON/NDJSON — nie.** Własne pomiary mówią wprost:
simdjson DOM wygrywa 24/24 na dużych rekordach, yyjson jest w granicach szumu na
małych. Konkurowanie z dwoma dojrzałymi bibliotekami na ich terenie to
najdroższy sposób na zero. Wartościowe jest to, co już jest: **wynik ujemny**.

## 6. Bramki i budżet

| Bramka | Warunek przejścia | Co jeśli nie |
| --- | --- | --- |
| B1 | PGO vs baza > 2× w jednym zadaniu, 12/12 rund | temat schodzi do „ciekawostka kompilatora”; publikować jako notatkę, nie jako odkrycie |
| B2 | Wersja 2 nie przegrywa w żadnej z 4 konfiguracji i na Clangu | **x86-64 zaliczone** (`pgo=0` i `pgo=1`, 12/12 na wszystkich korpusach napisowych). Otwarte: Clang, Windows, ARM64; jedyny minus to `json_numbers` w `paired` pod PGO (−3,51%) |
| B3 | Zgodność 30 160 + testy + brak wzrostu pamięci | **30 160 w obu przebiegach**, 153 728 porównań lokalnie, `test_json` 260 testów. Zostało: pełny zestaw testów na runnerze (jeden przebieg padł przy `-j96`, diagnostyka w toku) |
| B4 | Issue w CPythonie bez kontrargumentu w 30 dni | publikować jako wpis bez PR, nie zaczynać produktu |
| B5 | Ścieżka B: 3 rozmowy z zespołami, które mają problem z regresją po PGO | zamknąć temat, wrócić do A |

Budżet czasu: 2 tygodnie na B1–B3 (to gotowe przebiegi w Actions), 1 tydzień na
tekst i zgłoszenie, resztę dopiero po B4. Każdy kolejny prototyp poza limitem dwóch
na hipotezę łamie zasadę z `docs/PLAN.md` i jest tu wyraźnie zabroniony.

## 7. Ryzyka

- **Overclaiming.** Największe. Jedno zdanie typu „przyspieszyłem Pythona o 76%”
  bez „na długich napisach, w kompilacji PGO” kosztuje całe zaufanie do projektu.
- **Prawne.** Brak licencji (P0), CLA do CPythona, a przy SIMD warto sprawdzić, czy
  nie ma zależności patentowych (SSE2 jest dziś bezpieczne, AVX-512 bywa nie).
- **Techniczne.** Łatka do `_json.c` będzie się konfliktować przy każdej zmianie
  tego pliku; warto trzymać ją jako `git format-patch` z testem i odtwarzać w CI.
- **Finansowe.** Realnie: w najbliższych miesiącach z tego projektu nie ma
  przychodu. Jest za to mocny materiał na pozycję „osoba od wydajności Pythona”.
  Plan, który zakłada szybkie pieniądze, jest planem na rozczarowanie.

## 8. Lista „co dalej”

1. Dodać `LICENSE` i angielskie streszczenie w README. *(godzina)*
2. Uruchomić `variants="main json-v2" pgo=0` i `pgo=1` na GCC 15.2. *(CI)*
3. Uruchomić `pgo00 pgo11` w jednym zadaniu + deasemblacja + `-fopt-info-vec-missed`. *(CI)*
4. To samo na Clangu i na `macos-14` (ARM64). *(CI)*
5. Zmierzyć `json-v2` na ARM64 przez SWAR; dopiero potem pisać NEON. *(1 dzień)*
6. Sprawdzić wersję 2 na Windows (MSVC, `_M_X64`). *(CI)*
7. Podpisać CLA i przygotować `Misc/NEWS.d`. *(30 min + oczekiwanie)*
8. Zgłosić wynik PGO po bramce B1. *(szkic gotowy)*
9. Opublikować tekst po bramce B4. *(1 tydzień)*
10. Dopisać test łaty importów na Windows i rozważyć zdjęcie `_MS_WINDOWS`. *(1 dzień)*
11. Dodać DOI i badge CI. *(30 min)*
12. Wrócić do `LOAD_ATTR` i `**kwargs` dopiero po zamknięciu JSON-a. *(zgodnie z PLAN.md)*
