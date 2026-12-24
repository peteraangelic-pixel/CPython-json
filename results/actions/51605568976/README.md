# Izolacja PGO i LTO w dekoderze JSON CPythona

Cztery bazowe kompilacje rewizji `e67114d12` na tym samym runnerze Intel Xeon Platinum 8573C. GCC 15.2.0, wspólny cel `x86-64-v3`, ten sam standardowy trening PGO, wszystkie pomiary na logicznym CPU 0. Po czterech rundach rozpoznawczych zebrano osobną serię 12 rund w zrównoważonej kolejności. GitHub Actions zakończył zadanie w 28 minut. [Przebieg](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51605568976)

| Korpus | Bez obu opcji | Tylko LTO | Tylko PGO | PGO + LTO |
| --- | ---: | ---: | ---: | ---: |
| Długie ASCII | 17,390 µs | 17,318 µs | 68,329 µs | 145,133 µs |
| Długie Latin-1 | 19,905 µs | 19,969 µs | 83,236 µs | 114,612 µs |
| Szerokie Unicode | 23,454 µs | 23,439 µs | 165,123 µs | 187,820 µs |
| Mieszane długości | 254,280 µs | 249,368 µs | 363,371 µs | 521,269 µs |
| Liczby | 780,212 µs | 777,061 µs | 630,923 µs | 668,953 µs |
| Krótkie pola | 596,850 µs | 568,377 µs | 435,905 µs | 448,432 µs |
| Twitter | 3,128 ms | 3,042 ms | 3,105 ms | 3,190 ms |

Tabela podaje oddzielne mediany. W parach PGO+LTO względem bazy wydłużyło czas 8,30× dla ASCII i 8,01× dla szerokiego Unicode. Oba warianty PGO przegrały 12/12 rund dla długiego ASCII, Latin-1, szerokiego Unicode i mieszanych długości. PGO+LTO skróciło czas krótkich pól o 25,00% i liczb o 14,21%. Twitter z samym LTO zyskał 2,47%, a z PGO+LTO stracił 1,96% w tym przebiegu.

W `scanstring_unicode` i jego wydzielonej części `.cold` deasemblacja załadowanego modułu zawiera odpowiednio 119, 119, 0 i 0 wierszy z rejestrami `ymm` lub `zmm`, według kolejności z tabeli. To statyczna cecha wygenerowanego kodu. Wynik wiąże zmianę już z konfiguracją `--enable-optimizations`. Ta konfiguracja dodaje także `-fno-semantic-interposition`, obok flag profilu `-fprofile-use -fprofile-correction`. Wpływ decyzji wektoryzatora, rozkładu profilu i dodatkowej flagi nadal wymaga izolacji. LTO pogłębia stratę na długich napisach po włączeniu PGO.

Każde porównanie z bazą dało 30 160 zgodnych wartości lub pozycji błędu. Dotyczy to bazowych kompilacji, a ostateczna poprawka wymaga testów wydaniowych i drugiej maszyny. Zmiana flag globalnych mogłaby odebrać zyski widoczne na liczbach i krótkich polach.

[Próbki potwierdzające](matrix-12.json) · [Metadane](environment.txt) · [Pełny artefakt z poleceniami GCC, deasemblacją i obiema seriami](pgo-lto-samples.zip)

SHA-256 artefaktu to `20e8015dd15f0351028439110cc563b08044760318f1c7cad356bc597ba6f4d8`.
