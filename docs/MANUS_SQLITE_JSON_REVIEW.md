# Ocena kierunku JSON w SQLite

Przejrzana gałąź to `manus/sqlite-jsonb-experiments-2026-12-25` w `sqlite_ultra`, commit `77d6308`. Dwa nowe commity nad `correctness-predecode` dodają raporty, korpusy, benchmark oraz zadanie Actions. Porównania używają oficjalnego SQLite 3.53.4. Kod silnika `sqlite_ultra` i proponowane rozszerzenie `jsonidx` nie brały udziału w pomiarze. [Gałąź](https://github.com/peteraangelic-pixel/sqlite_ultra/tree/77d630824771170ab3a00b4092ec69a350e48e85) · [Plan Manusa](https://github.com/peteraangelic-pixel/sqlite_ultra/blob/77d630824771170ab3a00b4092ec69a350e48e85/docs/sqlite-jsonb-experimental-plan.md)

## Co potwierdzają pomiary Manusa

- Przejście z TEXT na JSONB skróciło czas ekstrakcji pierwszego klucza ze 103,054 do 28,360 ms na ARM64 i z 56,803 do 14,107 ms na x86-64 przy 100 tys. syntetycznych dokumentów po około 180 B. Zysk wyniósł odpowiednio 3,63× i 4,03× w tej operacji. To korzyść dostępna w obecnym SQLite. Przy decyzji o migracji trzeba uwzględnić koszt zapisu, semantykę walidacji i sposób odczytu danych.
- Przy 100 tys. elementów tablicy i dalszym odczycie pola z każdego obiektu `jsonb_each` skrócił czas względem `json_each` na tym samym wejściu JSONB około 1,9× na obu maszynach. Pomiar wykorzystuje istniejące funkcje SQLite.
- W zapytaniu filtrującym 200 tys. rekordów indeks wyrażenia skrócił czas skanu TEXT ze 180,637 do 0,154 ms na ARM64 i ze 101,626 do 0,080 ms na x86-64. To zmiana planu konkretnego zapytania. Porównanie pomija koszt budowy i utrzymania indeksu. Do oceny nowej implementacji trzeba porównywać ją z najlepszym dostępnym planem SQLite.
- Porównania obejmują syntetyczne dane i najlepsze czasy z krótkiej serii. Należy zachować próbki z przeplatanych rund i potwierdzić zysk na rzeczywistym zapytaniu z uwzględnieniem czasu zapisu, rozmiaru bazy i odsetka odczytów. Liczba wszystkich baz SQLite nie mówi, ile aplikacji intensywnie używa tych funkcji.

[Surowe wyniki ARM64](https://github.com/peteraangelic-pixel/sqlite_ultra/blob/77d630824771170ab3a00b4092ec69a350e48e85/benchmarks/sqlite-jsonb/results/results.json) · [Przebieg x86-64](https://github.com/peteraangelic-pixel/sqlite_ultra/actions/runs/51755804321)

## Współdzielenie pamięci podręcznej istnieje

W SQLite 3.53.4 `JSON_CACHE_ID` ma wartość ujemną. `sqlite3_get_auxdata()` dla takiego identyfikatora pobiera dane dostępne dla wszystkich funkcji tej samej przygotowanej instrukcji. `jsonCacheSearch()` sprawdza istniejące wpisy, a `jsonParseFuncArg()` zwraca trafiony wpis dla odczytu. Propozycja dodania pamięci współdzielonej przez różne wywołania funkcji opiera się więc na błędnym założeniu.

Sprawdziłem to na oficjalnej amalgamacji SQLite 3.53.4, źródło `bf7c7f30031888f4`. W kopii roboczej dodałem licznik trafień po `jsonCacheSearch()` i licznik wywołań przed `jsonConvertTextToBlob()` w `jsonParseFuncArg()`. Liczniki zerowałem przed każdym zapytaniem na 100 tys. dokumentów z generatora `gen_small_wide()`.

| Zapytanie | Konwersje TEXT | Trafienia pamięci podręcznej |
| --- | ---: | ---: |
| Dwa warunki Manusa | 100 000 | 42 856 |
| Cztery warunki Manusa | 100 000 | 75 201 |
| Cztery odczyty wymuszone na każdym wierszu TEXT | 100 000 | 300 000 |
| Te same cztery odczyty z kolumny JSONB | 0 | 0 |

Trzecia kontrola sumowała `json_extract` dla `$.nested.x`, `$.price`, `$.id` i `$.nested.ok` w każdym wierszu. TEXT i JSONB zwróciły tę samą sumę. Ten przypadek pokazał jeden parse na dokument w obrębie instrukcji. Gdy nadal trzeba przyspieszyć TEXT, należy zbadać koszt pierwszego parsowania albo scenariusz z mierzalną liczbą chybień, np. cykliczne odczyty wielu dokumentów. Współdzielenie wewnątrz instrukcji nie uzasadnia drugiej pamięci podręcznej. [Oficjalne źródło SQLite](https://sqlite.org/src/file/src/vdbeapi.c?ci=version-3.53.4) · [Kod funkcji JSON](https://sqlite.org/src/file/src/json.c?ci=version-3.53.4)

Dodatkowa kontrola na 3.53.4 dała `json_valid(jsonb('{}')) = 0` i `json_valid(jsonb('{}'),9) = 1`. Flaga 9 dopuszcza ścisły tekst JSON albo dokładnie sprawdzony JSONB. `json_error_position('{a:1}') = 0`, więc zamiana walidatora na tę funkcję może też zaakceptować tekst JSON5. Politykę walidacji trzeba ustalić jawnie. [Dokumentacja flag json_valid](https://www.sqlite.org/json1.html#the_json_valid_function)

## Zwykły indeks pokrywający jako punkt odniesienia

Powtórzyłem agregację ceny po statusie z raportu Manusa w standardowej bibliotece SQLite 3.53.4, GCC 14.2 `-O2`, Intel Xeon Platinum 8573C, jeden przypisany CPU, baza w pamięci. Wszystkie cztery zapytania zwróciły `101254.56` na 200 tys. rekordów z `gen_index_rows()`. Tabela podaje medianę 12 rund z rotacją kolejności.

| Implementacja zapytania | Mediana |
| --- | ---: |
| Indeks wyrażenia tylko po statusie | 1,997 ms |
| Złożony indeks pokrywający po statusie i cenie | **0,130 ms** |
| Oryginalna tabela pomocnicza z podzapytaniem | 20,098 ms |
| Tabela pomocnicza ze złączeniem indeksowanym po `(rid,path)` | 1,486 ms |

```sql
CREATE INDEX t_status_price ON t(
    json_extract(doc,'$.status'),
    json_extract(doc,'$.price')
);
SELECT round(sum(json_extract(doc,'$.price')),2)
FROM t INDEXED BY t_status_price
WHERE json_extract(doc,'$.status')='active';
```

`EXPLAIN QUERY PLAN` potwierdził indeks pokrywający. W kontroli tabeli pomocniczej wyszukiwanie odbywało się najpierw po `(path,value)`, a następnie złączenie po `(rid,path)`. Oba wyniki pokazują, że warto sprawdzić zwykłe SQL przed implementacją tabeli wirtualnej. Pomiar obejmuje ciepłe odczyty i nie mierzy narzutu zapisu. Dla ścieżek dobieranych dynamicznie trzeba użyć innego korpusu i uwzględnić pełny koszt utrzymania indeksu.

## Decyzja o priorytetach

1. **SQLite to obiecujący osobny kierunek o dużych możliwych zyskach dla wybranych aplikacji.** Najpierw należy wskazać rzeczywiste powolne zapytanie i porównać stock TEXT, JSONB, indeks wyrażenia oraz indeks pokrywający. Rozszerzenie ma uzasadnienie, jeśli ścieżki dobierane w czasie działania są częste, a prosta tabela pomocnicza wykazuje przewagę po doliczeniu kosztu zapisu. Dopiero wtedy warto integrować je z planistą.
2. **Prace w rdzeniu SQLite uzależnić od profilu.** Pamięć na całą instrukcję już istnieje. Tablica przesunięć sama daje bezpośredni dostęp według pozycji, a odszukanie klucza obiektu po nazwie wymaga osobnego indeksu nazw. Zmiana formatu BLOB zwiększa koszt zgodności i aktualizacji dokumentów. Pierwszą próbę indeksowania dużych obiektów można wykonać w pamięci bez zmiany formatu pliku.
3. **CPython ma bardziej zaawansowanego kandydata na własną poprawkę.** Split-scalar ma sprawdzoną zgodność i wynik 9,08% na dokumencie Twittera w pełnej kompilacji PGO+LTO. Żeby ocenić wartość wdrożenia, pozostają ARM64 i pomiar rzeczywistego zadania od bajtów do bajtów. Przewagi standardowego JSONB nad TEXT ani indeksu nad skanem nie należy przypisywać przyszłej łatce SQLite. [Wyniki CPythona](../results/actions/51695802573/gcc15-release/)

## Aktualizacja po commitach 60f864a i cd084ee

Manus dodał archiwum pierwszego przebiegu x86-64, macierz czterech runnerów oraz raport porównujący AMD EPYC z wcześniejszym ARM64. Zmiany dotyczą CI, dokumentacji i wyników. Oba nowe przebiegi macierzy przeszły kontrole zgodności. [Zmiany gałęzi](https://github.com/peteraangelic-pixel/sqlite_ultra/compare/77d630824771170ab3a00b4092ec69a350e48e85...cd084ee8c9c50292b055fcfa144afa14049ff6cf)

- Z plików pierwszej macierzy odtworzyłem wyniki trzech przydziałów EPYC. JSONB dawał medianę 3,43× dla odczytu pierwszego klucza małego dokumentu i 9,13× dla długości dużej tablicy. W teście pozycji błędu na danych z Unicode iloraz TEXT do JSONB wyniósł 0,84×, czyli JSONB potrzebował około 19% więcej czasu. Wszystkie cztery przydziały miały zgodne wyniki. [Próbki i konfiguracje](https://github.com/peteraangelic-pixel/sqlite_ultra/tree/cd084ee8c9c50292b055fcfa144afa14049ff6cf/benchmarks/sqlite-jsonb/results/x86-github-actions-51756281543)
- Druga macierz przydzieliła jednego AMD EPYC i trzy Intel Xeon. Logi pokazały przewagę JSONB 3,70–4,28× dla pierwszego klucza małego dokumentu i cztery zaliczone sprawdzenia zgodności. Przydział sprzętu zależy od runnera. [Drugi przebieg macierzy](https://github.com/peteraangelic-pixel/sqlite_ultra/actions/runs/51756625882)
- Nowe dane wzmacniają punkt odniesienia do eksperymentu SQLite. Nadal porównują dwie reprezentacje w standardowym SQLite 3.53.4. O ewentualnym pierwszeństwie SQLite przed CPythonem powinien zdecydować pomiar nowej zmiany względem dobrze dobranego standardowego zapytania.
