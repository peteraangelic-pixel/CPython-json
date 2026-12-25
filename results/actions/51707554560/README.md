# Wersja 3 łatki bez PGO: potwierdzenie na x86-64

Przebieg [`51707554560`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51707554560)
na Ubuntu 26.04.1, GCC 15.2.0, `enable_pgo=0`, `variants="main json-v3"`,
`run_tests=0`, 12 rund, 30 160 zgodnych wartości lub pozycji błędu.

Wersja 3 to wersja 2 plus ścieżka AArch64/NEON. Na x86-64 kod jest identyczny,
więc ten przebieg kontroluje, że plik, który zastępuje wersję 2, daje te same
wyniki: **+43,10%** długiego ASCII, **+44,43%** mieszanych, **+41,77%** Latin-1,
**+16,95%** ucieczek i **+6,42%** krótkich pól, wszystkie 12/12. W `paired`
dochodzi `json_small` +0,80% (12/12) i `json_numbers` +0,26% (10/12).

Jedyna różnica względem przebiegu [`51704480481`](../51704480481/) to
`json_wide_text` −2,26% w `bench` przy **+0,14%** w `paired` i −0,01% (6/12)
w tamtym przebiegu. Korpus nie zawiera napisów 1-bajtowych, więc to rozrzut
między maszynami i układ kodu, nie koszt skanera; trzeba to jednak powtórzyć
na tym samym runnerze, jeśli wynik ma iść do PR.

Surowe adnotacje: [`annotations.txt`](annotations.txt).
