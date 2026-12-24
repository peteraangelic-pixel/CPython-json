# Pierwsza iteracja optymalizacji CPythona i JSON-u

## Wynik

W CPythonie skróciłem czas dekodowania długich napisów jednobajtowych o **60–63%** i koszt nieudanego wyszukania modułu o **34%**. To wyniki konkretnych operacji. W ostatniej serii trzy scenariusze pyperformance nie wykazały istotnej zmiany względem czystej gałęzi rozwojowej. Próba z wieloma krótkimi polami JSON była około **5% wolniejsza** także po zawężeniu szybkiej ścieżki. Łatka JSON jest eksperymentem ze znanym kosztem na tym obciążeniu.

Osobny prototyp NDJSON używa ponownie 64 KiB pamięci na dokument. Na telemetrycznych rekordach skracał czas o **14–18%** względem domyślnego yyjson w dwóch przebiegach. Przewaga nad wbudowaną pulą była mniejsza i miała zmienny znak między rundami. Przy większych rekordach z próbki Twitter najszybszy był simdjson.

## CPython

Kandydat zawiera dwie osobne zmiany w CPythonie `e67114d`. `FileFinder` na systemach poza Windows omija budowanie ścieżek do nazw nieobecnych w pamięci podręcznej katalogu przy zwykłym poziomie logowania. Tryb `-vv` nadal raportuje próby. Dekoder JSON pomija bezpieczne bloki po osiem bajtów w pierwszym fragmencie wartości tekstowej. Klucze, reprezentacje dwu- i czterobajtowe oraz kolejne fragmenty napisu zawierającego sekwencje ucieczki korzystają z pętli skalarnej. Pierwszą wersję i jej wyniki zachowałem w `experiments/v1`.

| Test | CPython 3.14.11 | Czysty `main` | Kandydat | Zmiana czasu względem `main` |
|---|---:|---:|---:|---:|
| `json.loads()` długich napisów ASCII | 77,7 µs | 75,1 µs | 30,7 µs | −60,4% |
| `json.loads()` długich napisów Latin‑1 | 87,9 µs | 88,3 µs | 33,1 µs | −63,1% |
| `json.loads()` wielu krótkich pól | 1060 µs | 797 µs | 840 µs | +5,2% |
| Wyszukanie brakującego modułu w `FileFinder` | 3,76 µs | 3,19 µs | 2,04 µs | −33,8% |
| Start nowego procesu z `site` | 18,46 ms | 17,52 ms | 17,74 ms | +0,3% |
| Start procesu i `import asyncio` | 106,03 ms | 95,06 ms | 95,21 ms | −0,8% |

Czasy to mediany osobnych próbek. Procent to mediana zmian z par w tej samej rundzie, więc może nieznacznie różnić się od ilorazu czasów z tabeli. Wyniki 3.14.11 dają kontekst. Miarą efektu zmian jest porównanie z `main` na tym samym commicie.

W standardowym scenariuszu `pyperformance json_loads` średnie wyniosły **36,3 µs / 29,2 µs / 29,6 µs**. Większość różnicy wobec 3.14.11 występowała już na `main`. Dla `python_startup` czysty `main` i kandydat osiągnęły odpowiednio 17,3 ms i 17,7 ms, a dla `stdlib_startup` 285 ms i 278 ms. `pyperf` ocenił te trzy porównania z `main` jako nieistotne statystycznie. Pierwsza seria pokazała spowolnienie `python_startup`, którego ostatnia seria i przeplatane próby nie potwierdziły.

Dodatkowo wczytałem oba rozszerzenia `_json` w jednym procesie CPythona i przeplatałem wywołania dwóch dekoderów. Ta próba pokazała **−60,5% i −61,4% czasu** dla długich napisów ASCII i Latin‑1 oraz **+5,0% czasu** przy wielu krótkich polach. Próba kontrolna z samymi liczbami różniła się o około 4%, mimo że zmiana dotyczy skanowania napisów. Małe różnice trzeba interpretować ostrożnie.

Kandydat przeszedł **1654 testy** z pięciu zestawów CPythona, z 35 pominięciami zgłoszonymi przez runner. Sprawdziłem również **17 288** wyników i pozycji błędów dekodowania względem czystego `main`, z przypadkami wokół granic bloków, długimi kluczami i sekwencjami Unicode. Obie łatki dają się zastosować osobno na czystym `e67114d`.

## Oddzielny eksperyment NDJSON

| Dane | Domyślny yyjson | Pula yyjson | Prototyp z buforem | simdjson DOM |
|---|---:|---:|---:|---:|
| Telemetria, pierwsza seria | 143 ns/rekord | 125 ns | **119 ns** | 129 ns |
| Telemetria, powtórzenie | 127 ns/rekord | 120 ns | **109 ns** | 119 ns |
| Twitter, pierwsza seria | 3273 ns/rekord | 3172 ns | 3062 ns | **2209 ns** |
| Twitter, powtórzenie | 3359 ns/rekord | 3120 ns | 3230 ns | **2090 ns** |

`yyjson 0.12.0` i `simdjson 4.2.4` pochodzą z oficjalnych tagów. Wszystkie warianty parsowały pełne rekordy i odczytywały te same dwa pola. Przed pomiarem porównałem całe drzewa wyników między wariantami yyjson oraz oba pola każdego rekordu z wynikiem simdjson. Po wyczerpaniu bufora prototyp korzysta ze zwykłego alokatora yyjson. Test wyczerpania bufora i błędnych danych przeszedł również z ASan, UBSan i LeakSanitizerem.

## Zakres pomiarów

Pomiary wykonałem w maszynie wirtualnej Linux x86‑64 z GCC 14.2, kompilując CPythona z `-O3`, bez PGO i LTO. Próby były przypięte do jednego procesora logicznego. Własne benchmarki wykonywały warianty w zmiennej kolejności. Scenariusze startu uruchamiały nowy proces i korzystały z rozgrzanej pamięci podręcznej systemu. Dane NDJSON były już w pamięci. Wyniki na ARM, w innych systemach i na rzeczywistych usługach pozostają do sprawdzenia. Żadna ze zmian nie została opublikowana w repozytorium projektu źródłowego.

Instrukcje są w `REPRODUKCJA.md`. Pakiet zawiera łatki, kod pomiarów, surowe próbki, wyniki testów i dane pierwszej iteracji.
