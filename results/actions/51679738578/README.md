# Wariant split-scalar z drugiej gałęzi

Bazowe i zmodyfikowane moduły `_json` bez PGO, ten sam interpreter CPythona, GCC 15.2.0, x86-64-v3 i AMD EPYC 9V74. Sterownik mierzył `JSONDecoder.decode()` w jednym procesie w 12 przeplatanych parach. Workflow nie przypinał prób do jednego CPU. [Przebieg i pełny artefakt](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51679738578)

| Korpus | Split-scalar | Dotychczasowy SWAR |
| --- | ---: | ---: |
| Długie ASCII | +37,41% | −33,06% |
| Długie Latin-1 | +38,52% | −37,77% |
| Mieszane długości | +10,04% | +7,38% |
| Krótkie pola | +3,21% | −0,11% |
| Szerokie Unicode | −0,48% | −0,43% |
| Twitter | −0,71% | +1,38% |

Procent oznacza medianę skrócenia czasu. Split-scalar wygrał 12/12 par dla długiego ASCII, Latin-1 i mieszanych długości. Rozrzut na dokumencie Twittera wynosił odpowiednio 3,84 i 4,35 pp dla split-scalar i SWAR. W tej serii brak wyraźnego zysku na Twitterze. BMP i CITM pozostają do sprawdzenia.

**Ograniczenie wyników oznaczonych PGO.** W kompilacji CPythona plik obiektowy zmienił nazwę między zbieraniem a odczytem profilu z `*-gen.o` na `*-pgo.o`. W odrębnym mikrobenchmarku nazwa programu zmieniła się z `repro_gen` na `repro_pgo`. W obu logach GCC zgłosił brak pliku `.gcda`. Wyniki oznaczone PGO nie rozstrzygają wpływu informacji z profilu ani wpływu krótszego treningu. W naszym istniejącym eksperymencie profilowym zachowujemy ścieżkę obiektu i przerywamy kompilację przy `missing-profile` lub `coverage-mismatch`. Przypadek porażki wektoryzacji po rzeczywistym użyciu profilu jest już udokumentowany. [Potwierdzony eksperyment PGO](../51612845344/) · [Mikrobenchmark drugiej gałęzi](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51678674272)

[Próbki split-scalar](paired-plain-split.json) · [Próbki SWAR](paired-plain-swar.json) · [Ostrzeżenia kompilatora](missing-profile.txt) · [Metadane](env.txt) · [Kod i pochodzenie](../../../experiments/cpython-json-split-scalar/)

W lokalnej kontroli split-scalar przeszedł 7 696 prób bezpośredniego skanowania i `test_json` z 252 uruchomionymi oraz 3 pominiętymi testami. Poprawiony samodzielny mikrobenchmark skompilował się z rzeczywistym profilem na GCC 14.2. W pojedynczej serii syntetycznej PGO split-scalar skrócił czas długiego ASCII o 19,1% i wydłużył BMP o 32,9%. SWAR skrócił czas długiego ASCII o 78,1%. Te pomiary dotyczą samodzielnej pętli. Przed wnioskami o CPythonie trzeba powtórzyć test w pełnym module. [Lokalna próba bez profilu](local-gcc14-plain.txt) · [Lokalna próba z profilem](local-gcc14-pgo.txt)
