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
