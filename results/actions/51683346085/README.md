# Split-scalar i SWAR przy zweryfikowanym PGO

GCC 15.2.0, AMD EPYC 7763, x86-64-v3, logiczny CPU 0, bez LTO. Trzy moduły korzystały z jednego bazowego interpretera. Każdy moduł przeszedł standardowy trening PGO z 10 623 uruchomionymi testami, ziarnem 42 i `PYTHONHASHSEED=42`. Kompilacja wymagała danych profilu zgodnych z obiektem. [Przebieg i artefakt](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51683346085)

Oszczędność czasu standardowego `json.loads()` względem bazy. Sterownik w Rust zmieniał kolejność trzech wariantów w 12 rundach.

| Korpus | SWAR | Split-scalar |
| --- | ---: | ---: |
| Twitter | +7,62% | **+15,08%** |
| CITM | +3,86% | +3,91% |
| Długie ASCII | **+76,31%** | +22,43% |
| Długie Latin-1 | **+76,32%** | +22,69% |
| Dwubajtowy Unicode | +30,77% | **+46,34%** |
| Czterobajtowy Unicode | +34,57% | **+57,77%** |
| Mieszane długości | **+54,75%** | +16,45% |
| Sekwencje ucieczki | **+6,21%** | +1,02% |
| Krótkie pola | +0,53% | +2,80% |
| Liczby | +3,76% | +5,97% |

Na Twitterze split-scalar skrócił czas względem SWAR o 8,23% (12/12, IQR 0,95 pp). Różnica między kandydatami na CITM wyniosła 0,68% na korzyść split-scalar (8/12, IQR 2,73 pp). W osobnym pomiarze modułów we wspólnym procesie split-scalar skrócił czas względem bazy o 14,70% na Twitterze i 3,95% na CITM. Kod badanych symboli nie zawierał odwołań do `ymm` lub `zmm` w żadnym wariancie.

Wszystkie trzy moduły przeszły `test_json` z 252 uruchomionymi i 3 pominiętymi testami. Obie łatki dały po 30 160 zgodnych wyników lub pozycji błędu względem bazy. Split-scalar przeszedł również 7 696 prób bezpośredniego skanowania. [Testy](validation.txt) · [Próbki json.loads](bench.json) · [SWAR we wspólnym procesie](paired-swar.json) · [Split-scalar we wspólnym procesie](paired-split.json) · [Metadane](environment.txt)

Lokalna próba rozpoznawcza na GCC 14.2 użyła krótszego treningu `test_json` i sześciu rund. W `json.loads()` split-scalar skrócił czas czterobajtowego Unicode o 34,51%, a długie ASCII zwolniło o 57,27%. Różnica kompilatora, treningu i sprzętu wymaga kontroli przed wyborem łatki. Najpierw porównać obie łatki z pełnym treningiem na GCC 14 oraz w konfiguracji wydaniowej z LTO. Jeżeli strata na jednobajtowych danych się potwierdzi, sprawdzić jeden wariant łączący szybką ścieżkę jednobajtową z osobnymi pętlami dla szerszego Unicode. [Próbki lokalne](local-gcc14-bench.json) · [Metadane lokalne](local-gcc14-environment.txt)
