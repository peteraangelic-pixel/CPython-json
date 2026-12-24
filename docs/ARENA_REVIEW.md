# Wspólny przegląd eksperymentów CPythona

Przegląd obejmuje wszystkie siedem commitów gałęzi `arena/52a636e5-cpython-json` do `da08b4d`. Importy i dekoder JSON mają eksperymentalne łatki z wcześniejszej pracy w tym repozytorium. Drugi agent rozdzielił warianty, znalazł warunki, w których wynik zmienia znak, i dodał narzędzia do pomiaru. Zmiany w narzędziach są dostępne na `main`.

| Commit | Co wnosi |
| --- | --- |
| [923ac14](https://github.com/peteraangelic-pixel/CPython-json/commit/923ac14) | Osobne kompilacje `import-only` i `json-only`, opcja PGO+LTO, metadane kompilacji, kody maszynowe, rozgrzewka, raport par z IQR, porównania pyperformance i testy ASan/UBSan dla bufora NDJSON. |
| [96eb716](https://github.com/peteraangelic-pixel/CPython-json/commit/96eb716) | Poprawka ścieżki raportów i zachowanie artefaktów również po nieudanym przebiegu. |
| [c46e259](https://github.com/peteraangelic-pixel/CPython-json/commit/c46e259) | Podsumowania i adnotacje Actions na podstawie wzorca z SQLite Ultra. |
| [ad7d19e](https://github.com/peteraangelic-pixel/CPython-json/commit/ad7d19e) | GCC 15.2 wektoryzuje bazowy skaner bez PGO. Pomiar izoluje wynik importów, JSON i alokatora NDJSON. |
| [f82499e](https://github.com/peteraangelic-pixel/CPython-json/commit/f82499e) | Worker Node.js i sterownik V8 w Rust, porównanie trzech pojemności bufora NDJSON oraz wpływu celu ISA na dwóch różnych runnerach. |
| [a1b0673](https://github.com/peteraangelic-pixel/CPython-json/commit/a1b0673) | Importy z PGO+LTO, podejrzenie utraty wektoryzacji bazowego skanera po zmianie kompilacji oraz wyniki dla V8. |
| [da08b4d](https://github.com/peteraangelic-pixel/CPython-json/commit/da08b4d) | Powtórzenie pomiarów samej łatki JSON z PGO+LTO, również z obu modułów w jednym procesie. |

## Ustalenia do wykorzystania

- **Importy.** W kompilacji z PGO+LTO pominięcie budowania ścieżki przy braku modułu dało 16,77% krótszy czas kontrolowanego wyszukania, 12/12 wygranych. Zestaw importów narzędzi CLI zyskał 0,95%, a zwykły start zwolnił o 0,54%. Pierwszy test zastosowania powinien oddzielić trafienia, chybienia i całe wywołania CLI, z osobnym pomiarem na Windows. [Pomiary z PGO i LTO](../results/actions/51522950779/) · [Pomiary bez PGO](../results/actions/51509057403/)
- **GCC i JSON.** Z PGO+LTO własna ścieżka skróciła czas długich napisów o około 77%, ale pogorszyła krótkie pola o 3,70% we wspólnym procesie. Wcześniejszy eksperyment z przełączaniem wektoryzacji na jednym runnerze pokazuje, że standardowy GCC 15.2 może odzyskać większość kosztu na długich napisach bez naszej łatki. Raport wektoryzacji z osobnej kompilacji nie opisuje automatycznie kodu mierzonej binarki. Porównanie PGO i LTO nadal wymaga wspólnego runnera i stałego celu ISA. [Artefakt PGO+LTO](../results/actions/51539136585/) · [Izolacja wektoryzacji](https://github.com/peteraangelic-pixel/CPython-json/blob/7a4eaad70656803dcf052e5972f09765837f362f/docs/SCANNER_COMPILERS.md)
- **Alokacja NDJSON.** Pierwotne przebiegi zmieniały sprzęt wraz z rozmiarem bufora, więc powtórzyłem serię na jednym procesorze. Na korpusie Twittera 4, 16 i 64 KiB dały odpowiednio 100%, 73% i 0% ponownych parsowań. Zwiększenie bufora usuwa ponowne parsowanie, a simdjson DOM pozostał szybszy w każdej próbie na tym korpusie. Dla małych rekordów porównać koszt tworzenia obiektów osobno od parsowania, jeśli analogiczny test w CPythonie pokaże istotny udział alokacji. [Pomiar kontrolowany](../results/ndjson/arena-controlled/) · [Actions 4 KiB](../results/actions/51522954975/) · [Actions 16 KiB](../results/actions/51522958786/) · [Actions 64 KiB](../results/actions/51509053894/) · [Actions 64 KiB z x86-64-v3](../results/actions/51522962402/)
- **V8.** Pomiary serializacji pokazują wartość szybkiej ścieżki zależnej od danych, zwłaszcza dla długich napisów i obiektów o powtarzalnej strukturze. W CPythonie jest to wskazówka do pomiaru kosztu przygotowania specjalizacji i powrotu do ścieżki ogólnej w dekoderze i odczycie atrybutu. [Pomiar V8](../results/v8/fast-path/)

## Kolejne eksperymenty w rdzeniu

1. **Odczyt atrybutów.** Z tych samych pomiarów spoza JSON, opisanych w audycie rdzenia, wybrać `LOAD_ATTR` jako pierwszy eksperyment w interpreterze. Zebrać statystyki realnych chybień, a wariant wielotypowy mierzyć obok zwykłej ścieżki jednego typu w przeplatanych rundach. Użyć kompilacji bazowej i kandydata z takich samych źródeł i flag. Przydatne elementy z gałęzi drugiego agenta to metadane, kontrola PGO+LTO, IQR i osobne próbki dla każdego obciążenia.
2. **Łączenie słowników.** Osobno zmierzyć częstotliwość podwójnego wyszukiwania przy `**kwargs`. Zachować semantykę powtórzonych kluczy i przypadków z efektami ubocznymi. Użyć tego samego sterownika i testować całe wywołanie funkcji.
3. **Importy i kompilator.** Wygenerować niezależne wyniki dla chybionych importów oraz dla rozruchu. Dla skanera JSON ustalić bazę w czterech konfiguracjach PGO/LTO przed oceną zmian progów krótkich i długich napisów.

[Audyt rdzenia i wyniki profilowania](CPYTHON_CORE_AUDIT.md)

## Weryfikacja największych różnic i pozostałe punkty przeglądu

Przeliczenie archiwalnych próbek bazowego CPythona odtwarza porównanie między przebiegami z tą samą wersją GCC i modelem CPU. Poniższe wartości dotyczą tej samej operacji w dwóch kompilacjach wykonanych w osobnych zadaniach Actions.

| Korpus JSON | Bez PGO i LTO | Z PGO i LTO | Iloraz czasów |
| --- | ---: | ---: | ---: |
| Długie ASCII | 9,846 µs | 40,897 µs | 4,15× |
| Długie Latin-1 | 11,184 µs | 48,596 µs | 4,35× |
| Szerszy tekst Unicode | 11,302 µs | 93,837 µs | 8,30× |
| Mieszane długości | 107,372 µs | 234,769 µs | 2,19× |
| Krótkie pola | 329,872 µs | 282,455 µs | 0,86× |
| Liczby | 498,403 µs | 471,299 µs | 0,95× |

Kod maszynowy bazowego skanera w przebiegu bez PGO zawiera 119 wierszy instrukcji z rejestrami `ymm`. W obu zbadanych kompilacjach z PGO+LTO w symbolu `scanstring_unicode` i jego części `.cold` brak instrukcji z rejestrami `ymm` lub `zmm`. To pomiar statyczny kodu, bez liczników wykonania. Porównanie nie izoluje osobnego wpływu PGO i LTO. [Bez PGO](../results/actions/51509057403/) · [Pierwszy przebieg PGO+LTO](../results/actions/51522950779/) · [Drugi przebieg PGO+LTO](../results/actions/51539136585/)

Wartość **8,30×** dotyczy różnicy między kompilacjami bazowego dekodera. W osobnym pomiarze łatki z PGO+LTO zysk dla tego samego korpusu Unicode wyniósł **11,46%** we wspólnym procesie. Skrócenie czasu o około **77%** dotyczyło długich napisów ASCII i Latin-1. Przełączenie samej flagi szybkiej serializacji w Node.js 26 dało z kolei **13,77%** na szerokim Unicode i **40,30%** na `twitter.json`. Iloraz **12,56×** z wcześniejszego V8 porównywał serializację z parsowaniem. [Łatka dekodera](../results/actions/51539136585/) · [Pierwotny pomiar V8](../results/actions/51524183047/) · [Kontrola flagi w V8](../results/v8/fast-path/)

- **Próg skanowania.** `len - next >= 32` mierzy pozostały rozmiar dokumentu. Nawet krótka wartość może więc wejść do ścieżki blokowej. To sprawdzalna hipoteza dla zaobserwowanego kosztu krótkich pól. Test powinien porównać wstępne skanowanie 8 i 16 bajtów z obecną wersją. Warto użyć rozkładu długości z aplikacji i zachować oddzielne obciążenia dla sekwencji ucieczki, Latin-1 i szerszego Unicode. [Kod skanera](../deliverables/cpython-json.patch)
- **Przypadek NUL i kilka sufiksów.** Próba na Linuksie potwierdziła zgodność `FileFinder` dla źródła, samego `.pyc`, pakietów, nazw Unicode, przypadków z NUL i komunikatów `-vv`. POSIX-owe `_path_join` zachowuje NUL. Potwierdzenie na Windows i macOS pozostaje osobnym zadaniem. [Próbnik i wyniki](../experiments/importlib/filefinder-review/)
- **Metodologia.** Do `main` trafiły metadane kompilacji, izolacja łatek, adnotacje z SQLite Ultra, IQR, raport ponownych parsowań, testy sanitizera i dodatkowe przypadki zgodności. W pomiarach współdzielonych runner nadal może zmienić procesor po przypięciu obrazu Ubuntu. Dla małych różnic potrzeba przeplatanych prób, zapisanych flag i tego samego runnera. Przy porównaniu NDJSON należy niezależnie zmieniać bufor, cel ISA oraz zakres walidacji przy ewentualnym dodaniu simdjson On Demand.
- **Testy z innych projektów.** Wzorzec z C_Rust uzasadnia sprawdzanie sterownika przez kontrolowane mutacje i pracę na całych partiach po stronie natywnej. Wyniki lokalności SQLite pomagają dobrać wymiary pomiaru, a przyczyny różnic pamięciowych w NDJSON wymagają własnego profilu. Dla zmian w rdzeniu warto osobno ustalić bazę i kandydata z tymi samymi flagami. [Kontrola jednej i dwóch klas w LOAD_ATTR](../experiments/cpython-core/attribute-cache/)
