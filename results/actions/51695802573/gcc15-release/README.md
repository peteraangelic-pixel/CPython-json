# Pełne kompilacje CPythona z PGO i LTO

Trzy interpretery z tej samej rewizji, po jednej kompilacji dla bazy i każdej łatki. GCC 15.2.0, Intel Xeon 6975P-C, x86-64-v3 i logiczny CPU 0. Konfiguracja zawierała `--enable-optimizations --with-lto`. Kompilacje mają zapisane pliki profilu, polecenia z `-fprofile-use` i logi standardowego treningu z ziarnem 42. Baza i split-scalar wykonały 10 623 testy treningowe. SWAR wykonał 10 625, ponieważ jego łatka dodaje dwa testy skanera. [Przebieg i pełny artefakt](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51695802573/job/159805041756)

| Korpus | SWAR | Split-scalar |
| --- | ---: | ---: |
| Twitter | −1,79% | **+9,08%** |
| CITM | +0,48% | +2,54% |
| Długie ASCII | **+70,90%** | +18,05% |
| Długie Latin-1 | **+71,70%** | +17,96% |
| Dwubajtowy Unicode | −0,08% | **+29,67%** |
| Czterobajtowy Unicode | +0,23% | **+29,54%** |
| Mieszane długości | **+49,84%** | +16,02% |
| Sekwencje ucieczki | +16,17% | +15,12% |
| Krótkie pola | −1,74% | −1,79% |
| Liczby | +1,70% | +2,46% |

Tabela podaje medianę skrócenia czasu `json.loads()` względem bazy. Mierzono po 12 rund w zrównoważonej kolejności. Split-scalar wygrał 12/12 prób na Twitterze z bazą oraz z SWAR. Zysk względem SWAR wyniósł tam 10,45%. Na CITM split-scalar wygrał z bazą 8/12 par przy IQR 4,17 pp. Na krótkich polach obie łatki przegrały po 12/12 prób. Wynik należy powtórzyć na drugiej maszynie przed rekomendacją łatki.

Wszystkie trzy kompilacje przeszły `test_json`. Każda łatka dała 30 160 zgodnych wyników lub błędów względem bazy. Split-scalar przeszedł też 7 696 prób bezpośredniego skanowania. Wynik dotyczy pełnych kompilacji tego CPythona na x86-64. [Próbki json.loads](bench.json) · [Metadane](environment.txt) · [Zapis profilu bazy](profile-main.txt) · [Zapis profilu SWAR](profile-json-only.txt) · [Zapis profilu split-scalar](profile-split-scalar.txt)

Split-scalar jest pierwszym kandydatem do weryfikacji na kolejnej architekturze, bo zyski na Twitterze i szerszym Unicode powtarzają się w dotychczasowych konfiguracjach. Kontrole przed rekomendacją obejmują krótkie pola, tekst z sekwencjami ucieczki oraz cały przebieg od wejściowych do wyjściowych bajtów. W przyszłym porównaniu profili można ujednolicić zestaw treningowy SWAR i bazy. [GCC 14.3](../gcc14-module/) · [Lokalne GCC 14.2](../local-gcc142/) · [GCC 15.2 bez LTO](../../51683346085/)
