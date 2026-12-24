# GCC 15.2.0 i regresja wektoryzacji po użyciu profilu

Wystarczy użyć profilu przy kompilacji samego modułu `_json`, aby odtworzyć zanik 32-bajtowej wektoryzacji pętli skanującej. Samo dołączenie `-fno-semantic-interposition` bez profilu pozostawia wektoryzację oraz czasy zbliżone do bazy.

Jeden interpreter bez PGO i LTO, jeden AMD EPYC 7763, GCC 15.2.0, x86-64-v3 i logiczny CPU 0. Porównano cztery warianty tego samego źródła, zawsze bez LTO. Po 12 przeplatanych par na dokument. Każdy końcowy moduł zaliczył `test_json` z 252 uruchomionymi i 3 pominiętymi testami. Sterownik sprawdzał też identyczność zdekodowanych dokumentów przy każdym pomiarze. [Workflow i pełny artefakt](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51612845344)

| Zmiana | Długie ASCII | Długie Latin-1 | Szerokie Unicode | Krótkie pola | Liczby | Twitter |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Sama flaga `-fno-semantic-interposition` | −0,14% | −0,09% | +0,61% | −0,13% | −0,92% | +0,07% |
| Sam profil | −253,09% | −265,32% | −518,19% | +10,52% | +8,65% | −11,56% |
| Profil przy już włączonej fladze | −363,59% | −406,53% | −696,34% | +9,35% | +14,22% | −17,36% |

Procent to mediana skrócenia czasu liczona w parach. Przykładowo −518,19% oznacza czas około 6,18 razy dłuższy. Sam profil wydłużył czas długiego ASCII 3,53× i Latin-1 3,65×. Z flagą opóźnienie wyniosło odpowiednio 4,64×, 5,07× i 7,96× dla trzech długich korpusów. Oba warianty profilowe przegrały po 12/12 par na każdym z nich i wygrały po 12/12 na krótkich polach oraz liczbach.

Diagnostyka z rzeczywistej kompilacji wskazuje dokładnie `Modules/_json.c:505`. Bez profilu GCC wektoryzuje tę pętlę wektorami 32-bajtowymi. Z profilem raportuje `not vectorized: unsupported control flow in loop`. Liczba linii z `ymm` lub `zmm` w obrębie skanera wynosi odpowiednio 119, 119, 0 i 0. To pozwala wskazać zmianę układu pętli widzianego przez wektoryzator. Konkretna transformacja wcześniejszych faz GCC pozostaje do ustalenia.

Warianty PGO wykonały ten sam standardowy zestaw treningowy, po 10 623 uruchomione testy, z niezależnymi losowymi ziarnami. Porównanie pomiędzy nimi miesza wpływ flagi z różnicą między profilami. Wymaga wspólnego profilu albo treningu ze stałym ziarnem, jeśli wpływ tej interakcji będzie dalej badany. Przebieg nie obejmował LTO i mierzył oba moduły w jednym procesie. [Macierz całego interpretera](../51605568976/)

Dalsza praca powinna porównać bazę i istniejącą łatkę przy tej samej kompilacji profilowej. Osobno można porównać stan pętli przed wektoryzacją, aby zredukować przypadek do testu GCC. Zyski PGO na krótkich polach i liczbach przemawiają za lokalną zmianą skanera.

[Metadane](environment.txt) · [Wycinek diagnostyki](diagnostics.txt) · [Próbki samej flagi](default-vs-no-interposition.json) · [Próbki samego profilu](default-vs-profile.json) · [Próbki profilu przy ustawionej fladze](no-interposition-vs-profile-no-interposition.json) · [Próbki dwóch wariantów profilowych](profile-vs-profile-no-interposition.json)
