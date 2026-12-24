# Kompilator i wektoryzacja w dekoderze JSON

Eksperyment porównuje referencyjny moduł `_json` z wersją zawierającą łatkę `cpython-json.patch`. Używa jednego procesu CPythona na każdą parę pomiarową. Kolejność ładowania modułów i pomiarów zmienia się między rundami. Łatka importlib pozostaje poza eksperymentem.

Każdy kompilator buduje cztery moduły przy użyciu ustawień zapisanych w pliku Makefile CPythona. Zmiennymi są źródło modułu i obecność flagi `-fno-tree-loop-vectorize`. Flaga wyłącza wektoryzację pętli w całym pliku `_json.c`. Wektoryzacja bloków prostoliniowych może pozostać włączona. Przebieg z `SCANNER_TARGET=x86-64-v3` zadaje ten sam zestaw instrukcji obu kompilatorom.

| Plik pomiarowy | Pierwszy moduł | Drugi moduł |
|---|---|---|
| `default-patch.json` | Referencyjny, domyślna wektoryzacja | Z łatką, domyślna wektoryzacja |
| `no-loop-vectorization-patch.json` | Referencyjny, bez wektoryzacji pętli | Z łatką, bez wektoryzacji pętli |
| `baseline-loop-vectorization.json` | Referencyjny, bez wektoryzacji pętli | Referencyjny, domyślna wektoryzacja |

Przed pomiarami skrypt sprawdza ścieżkę załadowanego modułu i uruchamia `test_json` z każdym modułem. Warianty dzielą pozostałe elementy interpretera i nie korzystają z nowych profili PGO. Diagnostyka wektoryzacji, kompletny wiersz kompilacji i dezasemblacja są zapisywane podczas budowy. Raport Rust podaje medianę skrócenia czasu w parach i rozstęp międzykwartylowy.

## Powtórzenie na Linuksie

Po zbudowaniu wersji `main` według instrukcji z [repozytorium](../deliverables/REPRODUKCJA.md), uruchom poniższe polecenie z katalogu głównego. Dobierz rdzeń z listy `taskset -pc $$`. Nazwy kompilatorów umieść po ścieżce do korpusu. Jawny cel `x86-64-v3` wymaga obsługi tych instrukcji przez procesor.

```bash
SCANNER_TARGET=x86-64-v3 LAB_ROUNDS=12 taskset -c 1 \
    bash scripts/compare-scanner-compilers.sh work/cpython work/build/main \
        work/simdjson/jsonexamples/twitter.json gcc gcc-14
```

[Przebieg z celami domyślnymi](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51525323223) · [Przebieg z celem x86-64-v3](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51525552800)

## Lokalny GCC 14.2

Na Intel Xeon Platinum 8573C, przy domyślnym celu GCC 14.2, włączenie wektoryzacji pętli w wersji referencyjnej zmieniło czas długich napisów o mniej niż 0,5% mediany w obu przypadkach. Rozstęp międzykwartylowy wyniósł 11,3 i 19,3 pp. Kompilator nie zgłosił wektoryzacji pętli skanującej napisy. Zysk łatki dla długich napisów utrzymywał się przy obu ustawieniach, a krótkie pola zwalniały. Wszystkie cztery moduły przeszły `test_json` z 252 uruchomionymi testami i trzema pominięciami. [Surowe wyniki i diagnostyka](../results/scanner-compiler/local-gcc14-default)

| Dane | Łatka z domyślną wektoryzacją | Łatka bez wektoryzacji pętli |
|---|---:|---:|
| Długie ASCII | +61,9% | +60,3% |
| Długie Latin‑1 | +61,2% | +59,6% |
| Mieszane długości | +31,7% | +29,1% |
| Krótkie pola | −4,9% | −6,3% |

Powtórzenie z jawnym celem `x86-64-v3` na tym samym lokalnym GCC 14.2 dało **+58,8% dla ASCII i +61,5% dla Latin‑1** przy domyślnej wektoryzacji oraz **+58,7% i +57,5%** po wyłączeniu wektoryzacji pętli. Długie napisy wygrały w każdej z ośmiu rund w obu konfiguracjach. [Próbki z celem x86-64-v3](../results/scanner-compiler/local-gcc14-x86-64-v3)

## Jeden runner z GCC 14.3 i 15.2

Na AMD EPYC 9V74 zmiana kompilatora odwróciła wynik łatki przy identycznym interpreterze i danych. GCC 15.2 raportuje wektoryzację referencyjnej pętli skanującej napisy z użyciem 32-bajtowych wektorów. Z tym ustawieniem sama wersja referencyjna skróciła czas długich napisów o **69,5% dla ASCII i 70,8% dla Latin‑1** względem wersji referencyjnej z wyłączoną wektoryzacją pętli. GCC 14.3 nie raportuje wektoryzacji tej pętli i jego porównanie referencyjne zmieniło się o mniej niż 0,5% dla obu obciążeń. [Przebieg](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51525323223) · [Próbki i diagnostyka](../results/actions/51525323223)

| Kompilator | Łatka, ASCII | Łatka, Latin‑1 | Łatka bez wektoryzacji pętli, ASCII | Łatka bez wektoryzacji pętli, Latin‑1 |
|---|---:|---:|---:|---:|
| GCC 14.3 | +55,6% | +56,7% | +56,0% | +56,6% |
| GCC 15.2 | −32,0% | −40,5% | +57,2% | +59,2% |

Każdy wynik w tabeli miał ten sam kierunek we wszystkich 12 parach. Wszystkie osiem modułów przeszło `test_json`. Test pokazuje, że wyłączenie wektoryzacji w pliku dekodera wystarcza do ponownego odwrócenia wyniku na jednym runnerze. Flaga wpływa też na inne pętle w `_json.c`, więc przypisanie całego efektu jednej instrukcji lub jednej pętli wymagałoby dalszego zawężenia eksperymentu.

## Powtórzenie przy wspólnym celu x86-64-v3

Na Intel Xeon 6975P-C oba kompilatory używały `-march=x86-64-v3`, a pomiary były przypięte do CPU 0. Tabela pokazuje procent skrócenia czasu po nałożeniu łatki. Liczby ujemne oznaczają spowolnienie. [Przebieg](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51525552800) · [Próbki i diagnostyka](../results/actions/51525552800)

| Kompilator i tryb | Długie ASCII | Długie Latin‑1 | Mieszane długości | Krótkie pola |
|---|---:|---:|---:|---:|
| GCC 14.3, domyślna wektoryzacja | +62,31% | +62,60% | +32,49% | −2,15% |
| GCC 14.3, bez wektoryzacji pętli | +62,07% | +61,83% | +33,10% | −2,46% |
| GCC 15.2, domyślna wektoryzacja | −0,62% | −5,27% | +21,22% | +1,91% |
| GCC 15.2, bez wektoryzacji pętli | +61,38% | +62,78% | +33,17% | −0,63% |

Dla referencyjnego modułu GCC 15.2 włączenie wektoryzacji pętli skróciło czas ASCII o **63,34%**, a Latin‑1 o **66,01%**. W obu przypadkach wygrało 12 z 12 rund, a rozstęp międzykwartylowy był poniżej 0,2 pp. Na GCC 14.3 obie zmiany czasu referencyjnego mieściły się w 0,12%. Wszystkie osiem modułów przeszło `test_json`. Na obciążeniu mieszanych długości łatka z normalną kompilacją wygrała 12 z 12 rund dla obu kompilatorów.

Wynik wyznacza cel kolejnej wersji skanera. Powinna zachować wydajność referencyjnej pętli na długich napisach w GCC 15.2, zachować zysk dla mieszanych długości i ograniczyć koszt krótkich pól obserwowany w GCC 14.3. Rozmiar zysku i regresji zależy od maszyny. Wszystkie te wyniki dotyczą obciążeń z laboratorium.
