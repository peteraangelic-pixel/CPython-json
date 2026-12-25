# GCC 14.3 z pełnym treningiem w module

GCC 14.3.0, Intel Xeon 6975P-C, x86-64-v3 i logiczny CPU 0. Trzy moduły korzystały z jednego bazowego interpretera. Każdy moduł przeszedł standardowy trening PGO z ziarnem 42, razem 10 623 uruchomione testy na moduł. Profile były odczytane w końcowych kompilacjach. LTO było wyłączone. [Przebieg i artefakty](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51695802573)

| Korpus | SWAR | Split-scalar |
| --- | ---: | ---: |
| Twitter | +1,60% | **+6,96%** |
| CITM | +2,64% | +2,94% |
| Długie ASCII | **+70,52%** | +17,29% |
| Długie Latin-1 | **+70,50%** | +17,28% |
| Dwubajtowy Unicode | +0,39% | **+30,00%** |
| Czterobajtowy Unicode | +1,69% | **+29,79%** |
| Mieszane długości | **+44,48%** | +11,75% |
| Sekwencje ucieczki | **+10,26%** | +5,18% |
| Krótkie pola | −0,07% | +1,94% |
| Liczby | +1,22% | +0,02% |

Tabela podaje medianę skrócenia czasu `json.loads()` względem bazy. Split-scalar wygrał 12/12 rund na Twitterze z bazą oraz z SWAR. Zmierzona przewaga nad SWAR wyniosła tam 5,03%. Na CITM obie łatki wygrały z bazą 8/12 rund, a rozrzut był większy od zmiany mediany. Split-scalar wygrał 12/12 rund także dla długiego ASCII, BMP i czterobajtowego Unicode. Wcześniejsza strata ASCII z lokalnego sprawdzenia GCC 14.2 i treningiem tylko na `test_json` nie powtórzyła się. Różnice sprzętu, wersji GCC oraz treningu uniemożliwiają przypisanie rozbieżności jednej przyczynie.

Wszystkie trzy moduły przeszły `test_json`. Obie łatki dały po 30 160 zgodnych wyników lub błędów względem bazy, a split-scalar przeszedł 7 696 prób bezpośredniego skanowania. [Testy](validation.txt) · [Próbki json.loads](bench.json) · [Split-scalar w jednym procesie](paired-split.json) · [SWAR w jednym procesie](paired-swar.json) · [Metadane](environment.txt)
