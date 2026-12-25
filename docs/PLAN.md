# Plan wydajności CPythona, JSON i V8

**Następny krok — sprawdzić split-scalar na kolejnej architekturze i w pełnym zadaniu od bajtów do bajtów.** Stan bieżący, decyzje i link do próbek są w [krótkim podsumowaniu](STATUS.md). Progi i budżety są propozycją projektu.

## Jak wybieramy pracę

- Mierzymy czas całego zadania, poprawność i szczytowe zużycie pamięci. Osobno zapisujemy czasy funkcji. Jeżeli dekodowanie zajmuje 20% czasu zadania, skrócenie go o połowę daje do 10% oszczędności przy niezmienionych pozostałych kosztach.
- Wspólny test dla Pythona i JavaScriptu obejmuje wczytanie z pamięci danych UTF-8, dekodowanie, wybór i przekształcenie pól oraz zapis JSON do bajtów. Wykorzystujemy publiczne dane Twittera i drugi niezależny zbiór, np. GeoJSON, z przypiętą wersją i sumą kontrolną. Sprawdzamy zgodność wyniku z bazą danego silnika. Każdy silnik porównujemy z jego własną bazą. Osobny test usługi mierzy przepustowość i p95 przy stałym obciążeniu dopiero dla zwycięzcy.
- Cel to 10% krótszy czas całego wybranego zadania. Już 2–5% powtarzalnej poprawy na częstej ścieżce uzasadnia dalszą pracę nad małą łatką. Żaden wynik z jednej funkcji nie jest prognozą dla wszystkich programów.

## Kolejność i warunki decyzji

| Priorytet | Eksperyment | Co decyduje o kolejnym kroku |
| --- | --- | --- |
| 1. Kompilacja CPythona | Po [macierzy PGO i LTO](../results/actions/51605568976/) zredukować przypadek skanera dla GCC 15.2 i rozdzielić wpływ profilu od `-fno-semantic-interposition`. Raportować wektoryzację z właściwej fazy kompilacji i linkowania. Sprawdzać kod maszynowy mierzonego modułu. | Długie ASCII z PGO i LTO zwolniło 8,30×, a krótkie pola i liczby zyskały. Wynik uzasadnia poprawkę lokalną. Przy ocenie najlepszej poprawki wykonać jedną kontrolę na Clangu. |
| 2. Dekoder CPythona | Porównać bazę i [łatkę](../deliverables/cpython-json.patch) w konfiguracji wydaniowej i w konfiguracji z wcześniejszą regresją. Próg 32 mierzy pozostały dokument. Sprawdzić kolejno odczyt pierwszych 8 i ewentualnie 16 bajtów oraz drugi rzeczywisty dokument już przy wyborze progu. | Wymagać zysku na całych dokumentach i sprawdzić krótkie pola, liczby oraz osobno Unicode dwu- i czterobajtowe. Liczby i regresje skanera mierzyć we wspólnym procesie oraz w standardowym `json.loads()` na obu interpreterach. [Wyniki łatki](../results/actions/51539136585/) |
| 3. JavaScript i V8 | Odtworzyć [niemal dwukrotny wzrost czasu parsowania Unicode](../results/v8/fast-path/) w Node 24 i 26 oraz [12,64% wzrostu czasu serializacji tekstu z sekwencjami ucieczki](../results/v8/fast-path/) w tej samej wersji Node 26 po włączeniu szybkiej ścieżki. Kontrolować pochodzenie i reprezentację napisu, rozgrzewkę i GC. | Jeśli efekt się utrzyma, zawęzić wersje i potwierdzić w powłoce V8 `d8`. Przed zmianą C++ potrzebujemy profilu i małego przykładu. Wynik dla przeglądarek potwierdzić w Chromium. Jeśli efekt zniknie, profilować liczby i małe obiekty na tych samych dokumentach. |
| 4. Rdzeń Pythona poza JSON | W [prototypie LOAD_ATTR](../experiments/cpython-core/attribute-cache/) dodać asercje układu pamięci i zachować próbę unieważnienia wersji przed promocją. Porównać czystą bazę oraz tę samą binarkę prototypu z wyłączoną i włączoną promocją w specjalizatorze. Sprawdzić jedną, dwie i cztery klasy, Richards i DeltaBlue. | Dwie naprzemienne klasy zyskały 30–33%, jedna traciła 3,56–8,85%. Jeśli straty pozostaną albo zabraknie zysku w programach, odłożyć prototyp. Następnie zmierzyć częstość podwójnego wyszukiwania przy [łączeniu słowników przez `**kwargs`](CPYTHON_CORE_AUDIT.md) w aplikacjach przed zmianą kodu C. |
| 5. JSON poza interpreterami | Dla strumieni NDJSON porównać yyjson i simdjson przy tej samej walidacji, ekstrakcji pól i obsłudze błędów. Mierzyć też pamięć i odsetek ponownych parsowań. | [simdjson DOM wygrał 24/24 na Twitterze](../results/ndjson/arena-controlled/). Własny bufor rozwijać tylko dla danych, gdzie daje przewagę nad najlepszą gotową opcją. Importy odłożyć do znalezienia aplikacji z dużym kosztem chybionych wyszukań. |

## Budżet i sprawdzanie wyników

1. **Jedna hipoteza na cykl.** Najpierw wykorzystać istniejące binarki, próbki i sterownik. Macierz w punkcie 1 wykorzystała cztery bazowe kompilacje w jednym zadaniu Actions. Kolejnych wariantów nie budować przed analizą wyników. Dla każdej kolejnej hipotezy najwyżej dwa prototypy i jedna dodatkowa seria w razie niejednoznaczności. Po wyczerpaniu limitu zapisać decyzję i przejść dalej.
2. **Tanie rozpoznanie.** Sprawdzić poprawność i wykonać cztery przeplatane rundy. Przy braku sygnału większego od szumu kontroli A/A i braku potwierdzenia w profilu odłożyć temat. Wstępne rundy służą wyłącznie selekcji.
3. **Potwierdzenie.** Co najmniej 12 nowych par AB/BA na jednym przypisanym CPU, bez równoległych konkurentów. Dla czterech konfiguracji rotować kolejność. Zapisać medianę skrócenia czasu w parach, rozstęp międzykwartylowy, wygrane i surowe próbki. Powtórzyć najlepszy wariant na drugiej maszynie, docelowo także ARM64. Sprawdzić aktualną wersję stabilną i tę samą rewizję źródeł z łatką i bez niej przy identycznych flagach.
4. **Warunek rekomendacji.** Wymagamy zgodności wyników i wyjątków, testów projektu oraz powtarzalnego zysku przekraczającego szum. Powtarzalna strata ponad 2% na częstym obciążeniu kontrolnym lub istotny wzrost pamięci wstrzymuje rekomendację. Dla CPythona uruchomić odpowiednie testy standardowe i pyperformance, dla V8 mjsunit i właściwe testy Test262. Dla zmian natywnych osobno sprawdzić sanitizery. Przygotować minimalną łatkę w C lub C++ z reprodukcją dla opiekunów projektu.
5. **Oszczędność tokenów.** Rust i Rayon przygotowują dane oraz analizują próbki. Python i JS wywołują badane API. Do kolejnej sesji wczytać ten plan, ostatnią decyzję i podsumowanie do 20 wierszy. Pełne logi, profile i kod maszynowy trzymać w artefaktach. Kluczowy dowód wymagający dłuższej dostępności zachować jako wycinek tekstowy lub uzasadnione archiwum. Czytać tylko fragmenty potrzebne do wyjaśnienia konkretnej różnicy. Zachować w repozytorium zweryfikowane próbki, metadane, skrypty i także wyniki ujemne.

## Decyzje

| Etap | Stan | Następna czynność |
| --- | --- | --- |
| 1 | [Cztery kompilacje zmierzone](../results/actions/51605568976/) | Przygotować minimalny przykład pętli skanera i oddzielić wpływ profilu od dodatkowych flag konfiguracji. |
| 1a | [Wpływ profilu odtworzony w samym module](../results/actions/51612845344/) | Zmianę przepływu sterowania przed wektoryzacją można dalej badać osobno. |
| 2a | [Łatka porównana przy wspólnych flagach PGO](../results/actions/51615897471/) | Przed zmianą progu sprawdzić osobne kontrole Unicode także na GCC 14.2 i na GCC 15.2 bez PGO. |
| 2b | [Split-scalar z Arena zweryfikowany bez PGO](../results/actions/51679738578/) | Porównać bazę i obie łatki z pełnym, weryfikowanym profilem. Włączyć BMP, CITM i kontrolę krótkich pól. |
| 2c | [Trzy moduły porównane z weryfikowanym PGO na GCC 15.2](../results/actions/51683346085/) | Potwierdzić zachowanie na GCC 14 z tym samym treningiem i z LTO. |
| 2d | [Potwierdzenie GCC 14.3](../results/actions/51695802573/gcc14-module/) i [trzech pełnych kompilacji PGO+LTO](../results/actions/51695802573/gcc15-release/) | Zmierzyć całe zadanie i powtórzyć kontrole krótkich pól oraz sekwencji ucieczki przed rekomendacją. |
