# Plan wydajności CPythona, JSON i V8

**Następny krok — punkt 1.** Stan wyjściowy to [2bfd5b3](https://github.com/peteraangelic-pixel/CPython-json/commit/2bfd5b3). To kolejka eksperymentów. Progi i budżety są propozycją projektu. Po każdym eksperymencie aktualizujemy pierwszy wiersz oraz dodajemy do tabeli decyzję i link do wyników.

## Jak wybieramy pracę

- Mierzymy czas całego zadania, poprawność i szczytowe zużycie pamięci. Osobno zapisujemy czasy funkcji. Jeżeli dekodowanie zajmuje 20% czasu zadania, skrócenie go o połowę daje do 10% oszczędności przy niezmienionych pozostałych kosztach.
- Wspólny test dla Pythona i JavaScriptu obejmuje wczytanie z pamięci danych UTF-8, dekodowanie, wybór i przekształcenie pól oraz zapis JSON do bajtów. Wykorzystujemy publiczne dane Twittera i drugi niezależny zbiór, np. GeoJSON, z przypiętą wersją i sumą kontrolną. Sprawdzamy zgodność wyniku z bazą danego silnika. Każdy silnik porównujemy z jego własną bazą. Osobny test usługi mierzy przepustowość i p95 przy stałym obciążeniu dopiero dla zwycięzcy.
- Cel to 10% krótszy czas całego wybranego zadania. Już 2–5% powtarzalnej poprawy na częstej ścieżce uzasadnia dalszą pracę nad małą łatką. Żaden wynik z jednej funkcji nie jest prognozą dla wszystkich programów.

## Kolejność i warunki decyzji

| Priorytet | Eksperyment | Co decyduje o kolejnym kroku |
| --- | --- | --- |
| 1. Kompilacja CPythona | Na jednej maszynie z GCC 15.2 zbudować tę samą bazę cztery razy. Osobno przełączyć optymalizację na podstawie profilu (PGO) i przy linkowaniu (LTO). Ustalić CPU, ISA, pozostałe flagi i trening obu wariantów PGO. Zapisać rzeczywiste polecenia kompilacji i kod maszynowy załadowanego modułu. Zmierzyć długie napisy, krótkie pola, liczby i całe dokumenty. | [Różnica 8,30×](ARENA_REVIEW.md) pochodzi z osobnych przebiegów. Jeśli się powtórzy, sprawdzić wektoryzację i dodatkowe flagi konfiguracji, przygotować minimalny przykład. Jeśli zniknie, zakończyć analizę kompilatora. Nie wyłączać globalnie PGO lub LTO na podstawie JSON. |
| 2. Dekoder CPythona | Porównać bazę i [łatkę](../deliverables/cpython-json.patch) w konfiguracji wydaniowej i w konfiguracji z wcześniejszą regresją. Próg 32 mierzy pozostały dokument. Sprawdzić kolejno koszt skalarnego odczytu pierwszych 8 i ewentualnie 16 bajtów z obsługą końca napisu, znaków ucieczki i granic bufora. | [Około 77% oszczędności na długim ASCII i 4,79% na Twitterze](../results/actions/51539136585/) uzasadniają test. Warunkiem dalszej pracy jest zysk na całych dokumentach i usunięcie powtarzalnych regresji na krótkich polach oraz liczbach. |
| 3. JavaScript i V8 | Odtworzyć [niemal dwukrotny wzrost czasu parsowania Unicode](../results/v8/fast-path/) w Node 24 i 26. Kontrolować pochodzenie i reprezentację napisu, rozgrzewkę i GC. Zmierzyć osobno serializację tekstu ze znakami ucieczki. Jeśli efekt się utrzyma, zawęzić wersje i potwierdzić w powłoce V8 d8. | Iloraz 12,56× zestawiał różne operacje. Porównujemy tę samą operację. Przed zmianą C++ potrzebujemy profilu i małego przykładu. Wynik dla przeglądarek potwierdzić w Chromium. Jeśli efekt zniknie, profilować liczby i małe obiekty na tych samych dokumentach. |
| 4. Rdzeń Pythona poza JSON | W [prototypie LOAD_ATTR](../experiments/cpython-core/attribute-cache/) przełączać dopuszczenie drugiego typu podczas specjalizacji w tej samej binarce. Sprawdzić jedną, dwie i cztery klasy, Richards i DeltaBlue. Porównać także z czystą bazą. | Dwie naprzemienne klasy zyskały 30–33%, jedna traciła 3,56–8,85%. Jeśli straty pozostaną albo zabraknie zysku w programach, odłożyć prototyp. Następnie zmierzyć częstość podwójnego wyszukiwania przy [łączeniu słowników przez `**kwargs`](CPYTHON_CORE_AUDIT.md) w aplikacjach przed zmianą kodu C. |
| 5. JSON poza interpreterami | Dla strumieni NDJSON porównać yyjson i simdjson przy tej samej walidacji, ekstrakcji pól i obsłudze błędów. Mierzyć też pamięć i odsetek ponownych parsowań. | [simdjson DOM wygrał 24/24 na Twitterze](../results/ndjson/arena-controlled/). Własny bufor rozwijać tylko dla danych, gdzie daje przewagę nad najlepszą gotową opcją. Importy odłożyć do znalezienia aplikacji z dużym kosztem chybionych wyszukań. |

## Budżet i sprawdzanie wyników

1. **Jedna hipoteza na cykl.** Najpierw wykorzystać istniejące binarki, próbki i sterownik. W punkcie 1 limit wynosi cztery bazowe kompilacje w jednym zadaniu Actions. Kolejnych wariantów nie budować przed analizą wyników. Dla każdej kolejnej hipotezy najwyżej dwa prototypy i jedna dodatkowa seria w razie niejednoznaczności. Po wyczerpaniu limitu zapisać decyzję i przejść dalej.
2. **Tanie rozpoznanie.** Sprawdzić poprawność i wykonać cztery przeplatane rundy. Przy braku sygnału większego od szumu kontroli A/A i braku potwierdzenia w profilu odłożyć temat. Wstępne rundy służą wyłącznie selekcji.
3. **Potwierdzenie.** Co najmniej 12 nowych par AB/BA na jednym przypisanym CPU, bez równoległych konkurentów. Dla czterech konfiguracji rotować kolejność. Zapisać medianę skrócenia czasu w parach, rozstęp międzykwartylowy, wygrane i surowe próbki. Powtórzyć najlepszy wariant na drugiej maszynie, docelowo także ARM64. Sprawdzić aktualną wersję stabilną i tę samą rewizję źródeł z łatką i bez niej przy identycznych flagach.
4. **Warunek rekomendacji.** Wymagamy zgodności wyników i wyjątków, testów projektu oraz powtarzalnego zysku przekraczającego szum. Powtarzalna strata ponad 2% na częstym obciążeniu kontrolnym lub istotny wzrost pamięci wstrzymuje rekomendację. Dla CPythona uruchomić odpowiednie testy standardowe i pyperformance, dla V8 mjsunit i właściwe testy Test262. Dla zmian natywnych osobno sprawdzić sanitizery. Przygotować minimalną łatkę w C lub C++ z reprodukcją dla opiekunów projektu.
5. **Oszczędność tokenów.** Rust i Rayon przygotowują dane oraz analizują próbki. Python i JS wywołują badane API. Do kolejnej sesji wczytać ten plan, ostatnią decyzję i podsumowanie do 20 wierszy. Pełne logi, profile i kod maszynowy trzymać w artefaktach. Czytać tylko fragmenty potrzebne do wyjaśnienia konkretnej różnicy. Zachować w repozytorium zweryfikowane próbki, metadane, skrypty i także wyniki ujemne.

## Decyzje

| Etap | Stan | Następna czynność |
| --- | --- | --- |
| 1 | Zaplanowany | Rozdzielić przełączniki PGO i LTO w skrypcie budowania z zachowaniem obsługi dotychczasowych wywołań. |
