# Split-scalar na ARM64

Dwie pełne kompilacje tej samej rewizji CPythona na Neoverse-V3, GCC 13.3.0, domyślne flagi bez PGO i LTO. Pomiary `json.loads()` na jednym logicznym CPU w 12 przeplatanych parach. [Przebieg Actions](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51759945567)

| Korpus | Oszczędność czasu | Wygrane |
| --- | ---: | ---: |
| Dwubajtowy Unicode BMP | **−43,95%** | 0/12 |
| Czterobajtowy Unicode | +2,24% | 11/12 |
| Długie ASCII | +3,99% | 12/12 |
| Długie Latin-1 | +3,56% | 12/12 |
| Sekwencje ucieczki | +2,71% | 12/12 |
| Krótkie pola | +0,03% | 7/12 |
| Twitter | +1,09% | 10/12 |
| CITM | +0,31% | 9/12 |

Dwubajtowy korpus zwolnił we wszystkich rundach, a rozstęp międzykwartylowy wyniósł 1,22 pp. Zyski na tych samych dokumentach były mniejsze niż na wcześniej badanym x86-64. Porównanie różnych konfiguracji nie pozwala przypisać rozbieżności architekturze, kompilatorowi lub PGO osobno. Wynik wstrzymuje rekomendację obecnej łatki dla ARM64. Następna analiza może porównać wygenerowaną pętlę dwubajtową i sprawdzić konfigurację wydaniową z PGO.

Obie kompilacje przeszły `test_json`. Zgodne były wartości lub błędy w 30 160 przypadkach i 7 696 bezpośrednich próbach skanowania. [Surowe próbki](bench.json) · [Metadane](environment.txt)
