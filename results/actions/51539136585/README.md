# Dekoder JSON z PGO i LTO

Drugi agent uruchomił CPythona w rewizji `e67114d` z GCC 15.2.0 na AMD EPYC 7763. Warianty bazowy i `json-only` zbudowano na tej samej maszynie z PGO i LTO. Test porównawczy potwierdził zgodność wartości i pozycji błędów w 30 160 przypadkach. [Przebieg Actions](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51539136585) · [Kod uruchomiony w Actions](https://github.com/peteraangelic-pixel/CPython-json/tree/a1b06731870fadf7138441b26aa38287dc7f1965) · [Raport autora eksperymentu](https://github.com/peteraangelic-pixel/CPython-json/blob/da08b4ddcf6d9833edbb6a71342ac0ac082d6d56/REVIEW.md)

## Ponowne przeliczenie wyników

Wartości w tabeli to mediany procentowego skrócenia czasu w parach. Liczba ujemna oznacza wydłużenie czasu. W drugim pomiarze moduły `_json` z obu kompilacji ładowano do tego samego procesu i zmieniano ich kolejność między rundami.

| Dane | Osobne procesy | Wspólny proces | Wygrane we wspólnym procesie |
| --- | ---: | ---: | ---: |
| Długie ASCII | +76,56% | +76,75% | 12/12 |
| Długie Latin-1 | +76,88% | +77,15% | 12/12 |
| Mieszane długości | +58,01% | +57,74% | 12/12 |
| Tekst wielobajtowy | +11,39% | +11,46% | 12/12 |
| `twitter.json` | +2,06% | +4,79% | 12/12 |
| Sekwencje ucieczki | +1,77% | +2,60% | 12/12 |
| Krótkie pola | +0,41% | −3,70% | 0/12 |
| Mały dokument | −1,02% | −0,87% | 3/12 |
| Liczby | −12,97% | −1,13% | 1/12 |

[Próbki z osobnych procesów](cpython-json-only.json) · [Próbki z jednego procesu](paired-json-only.json) · [Weryfikacja zgodności](check-json-only.txt) · [Środowisko](environment.txt)

## Kod maszynowy i ograniczenia

Symbol `scanstring_unicode` w referencyjnym module z mierzonej kompilacji PGO+LTO nie zawiera instrukcji używających rejestrów `ymm` ani `zmm`, również w części `.cold`. W archiwalnym przebiegu bez PGO symbol zawiera m.in. `vpcmpeqd` i `vptest` z rejestrami `ymm`. Raport `vec-main.txt` z przebiegu PGO+LTO zawiera informację o wektoryzacji pętli, ale skrypt tworzy go w osobnej kompilacji `gcc -c -O3` bez flag PGO i LTO. Przy wnioskowaniu o mierzonym module należy sprawdzać `disasm-main.txt`. [Oryginalny artefakt z kodem maszynowym](cpython-samples.zip) · [Skrypt kompilacji](https://github.com/peteraangelic-pixel/CPython-json/blob/a1b06731870fadf7138441b26aa38287dc7f1965/scripts/build-cpython.sh) · [Porównanie bez PGO](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51509057403)

Porównanie kompilacji z PGO+LTO i bez tych flag pochodzi z osobnych runnerów. Przyczynę różnicy należy sprawdzić na jednym runnerze z tym samym celem ISA i zestawem treningowym, zmieniając osobno PGO i LTO. Różnica dla liczb między dwoma sposobami pomiaru wymaga powtórzenia. Te pomiary nie rozstrzygają, z czego pochodzi regresja dla krótkich pól.

## Wykorzystanie w audycie rdzenia

- Porównywać bazę i łatkę na tym samym runnerze, w tej samej rewizji i z identycznymi flagami. Zapisywać metadane oraz kod maszynowy z mierzonych binarek.
- Mierzyć koszt jednego typu i zmiennych typów w `LOAD_ATTR` w oddzielnych procesach w przeplatanej kolejności. Zbierać liczniki chybień oddzielnie od pomiarów czasu. Powtórzyć zwycięskie warianty z PGO i LTO.
- Wynik importlib z PGO+LTO uzasadnia osobny eksperyment. Pominięcie budowy ścieżki skróciło czas syntetycznego wyszukania brakującego modułu o 16,77%, a wyniki pełnego rozruchu pozostały bliskie zera. [Analiza importlib](https://github.com/peteraangelic-pixel/CPython-json/blob/7a4eaad70656803dcf052e5972f09765837f362f/REVIEW.md)
