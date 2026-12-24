# Recenzja wyników i kolejność dalszych prac

## Decyzja

Najbardziej powtarzalny zysk w CPythonie daje pominięcie zbędnego budowania ścieżek przy braku modułu. Przed zgłoszeniem zmiany trzeba wyjaśnić ryzyko regresji rozruchu. Łatkę dekodera JSON i własny alokator yyjson pozostawiam jako eksperymenty ze względu na odmienne wyniki w Actions.

## Weryfikacja poza środowiskiem lokalnym

GitHub przydzielił po cztery procesory logiczne. Na Intel Xeon 6975P-C z Ubuntu 26.04 wersja bazowa przeszła 1651 testów i wariant z łatkami 1654 w pięciu zestawach. Oba przebiegi zgłosiły po 35 pominięć. Wersja sterownika użyta w CI porównała 16 896 przypadków. [Testy](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51490374252) · [Testy i benchmarki](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51490945796) · [Dane](results/actions/51490945796)

| Operacja | Skrócenie czasu w Actions | Wygrane w 12 rundach |
|---|---:|---:|
| Wyszukanie brakującego modułu | +34,58% | 12 |
| Start z importem asyncio | +0,82% | 10 |
| Zwykły start | −0,10% | 6 |
| Długie napisy ASCII | −3,41% | 0 |
| Długie napisy Latin‑1 | −5,23% | 0 |
| Krótkie pola | +2,41% | 12 |

Przy ładowaniu obu modułów w tym samym procesie w Actions uzyskaliśmy −0,31% dla ASCII oraz −6,93% dla Latin‑1. Zmiana efektu między maszynami występuje także po ograniczeniu wpływu rozruchu. Obie kompilacje używają tego samego commitu CPythona. Log Actions potwierdza użycie GCC, ale brakuje dokładnej wersji kompilatora. Przyczyna rozbieżności pozostaje otwarta.

## Co dał Rust z Rayonem

W 12 przeplatanych rundach przygotowanie i zapis 19 tys. rekordów zajęły w medianie 256,54 ms w Pythonie 3.12.14, 50,29 ms w Rust z jednym wątkiem oraz 43,87 ms przy dwóch wątkach. Wynik obejmuje start programu. Sprawdzałem zgodność plików po każdym przebiegu Rusta. Stosunek median to **5,85×**. Drugi wątek skrócił czas względem jednego o 13,1% w medianie zmian w parach. Duża część poprawy pochodzi z samej implementacji. Nowy generator zapisuje raz zserializowany zestaw tweetów wielokrotnie, podczas gdy poprzedni serializował każdy tweet przy każdym powtórzeniu. [Próbki](results/rust/generator.csv) · [Procedura](examples/generator.rs)

Rayon tworzy zestawy danych, uruchamia niezależne partie kontroli i czyta raporty równolegle. Test jednostkowy sprawdza tę samą kolejność przypadków na jednym i trzech wątkach. Między sterownikiem a interpreterem przekazujemy cały dokument lub partię przypadków. Koszt przesłania danych pozostaje poza pomiarem dekodera. W trybie rozruchu mierzony jest nowy proces wraz z jego zakończeniem.

## Co wytrzymało powtórzenie na lokalnej maszynie

W tabeli podano mediany procentowego skrócenia czasu z par kolejnych prób. Minus oznacza spowolnienie. Podstawą porównania jest ten sam commit CPythona 3.16.0a3+dev bez łatek. Wydanie 3.14.11 stanowi historyczny punkt odniesienia.

| Operacja | Pierwszy sterownik | Sterownik Rust | Oba dekodery w jednym procesie, sterownik Rust |
|---|---:|---:|---:|
| Długie napisy ASCII | +60,4% | +62,9% | +61,4% |
| Długie napisy Latin‑1 | +63,1% | +61,8% | +59,8% |
| Wiele krótkich pól | −5,2% | −2,3% | −7,0% |
| Próbka Twitter | +5,1% | +3,3% | −1,0% |
| Brak modułu w jednym katalogu | +33,8% | +32,8% | — |
| Start z importem asyncio | +0,8% | +0,7% | — |

W obu seriach długie napisy i brakujący moduł wygrywały 12 z 12 rund. Zmieniliśmy formatowanie części danych i sposób losowania liczb, więc każdą kolumnę należy interpretować osobno. [Pierwsza seria](results/cpython.json) · [Nowe procesy](results/rust/cpython.json) · [Wspólny proces](results/rust/paired.json)

### JSON w CPythonie

Warunek `len - next >= 32` mierzy liczbę znaków do końca dokumentu. Krótkie wartości na początku tablicy również płacą za przygotowanie testu blokowego. Pominięcie kluczy w drugiej wersji nie usunęło spowolnienia. W oficjalnym obciążeniu `json_loads` kolejne porównanie wyniosło 30,0 i 29,8 µs, a pyperf ocenił różnicę jako nieistotną. Do deklaracji przyspieszenia całej biblioteki potrzebne są szersze dane.

Na lokalnej maszynie rozszerzony zestaw 21 896 porównań z czystym interpreterem uzyskał identyczne wartości lub typy, komunikaty i pozycje błędów. Obejmuje wszystkie wartości bajtu na ośmiu przesunięciach, dwa tryby ścisłości, klucze i wartości, sekwencje ucieczki oraz 5000 mieszanych przypadków. [Kontrola](results/rust/extended-check.txt)

### Importy

W próbie `python_startup` z pyperformance czas wzrósł z 19,1 do 23,0 ms. Po odwróceniu kolejności i zwiększeniu liczby procesów z 6 do 10 było to 18,9 i 20,1 ms. Oba przebiegi wskazują ryzyko regresji. Przeplatany test rozruchu dawał zmienny wynik. Z kolei `stdlib_startup` skrócił się z 320 do 293 ms w jednej serii. Rozrzut na maszynie wirtualnej i łączna kompilacja dwóch łatek utrudniają przypisanie efektu. [Przebieg podstawowy](results/rust/pyperf/original.log) · [Odwrócona kolejność](results/rust/pyperf/reverse.log)

### NDJSON poza CPythonem

Na lokalnym Intelu prototyp oszczędził 17,5% i 14,1% czasu względem domyślnego yyjson na krótkich rekordach. Na AMD EPYC 9V74 w Actions był o 1,85% wolniejszy od domyślnego alokatora i o 3,49% wolniejszy od puli yyjson. Dla większych rekordów z Twittera simdjson DOM wygrał wszystkie 12 rund z prototypem na AMD. Każda konfiguracja korzysta z innych warunków sprzętowych i systemowych. Sama zmiana procesora nie wyjaśnia jeszcze różnicy. [Próbki z Actions](results/actions/51490867986) · [Przebieg](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51490867986)

Powtórzenie w Actions na Intel Xeon Platinum 8573C dało dla telemetrii 7,46% oszczędności względem domyślnego yyjson i 3,81% względem puli. W obu porównaniach prototyp wygrał 12 z 12 rund. Dla większych rekordów simdjson DOM ponownie wygrał 12 z 12 rund. [Drugi przebieg NDJSON](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51491621820) · [Próbki](results/actions/51491621820)

## Następne eksperymenty

**Pierwszeństwo ma rozbieżność dekodera.** Na tym samym runnerze zbudować obie wersje kolejno za pomocą GCC 14.2 i domyślnego GCC z Ubuntu. Zapisać wersje, pełne flagi, ścieżki ładowanych modułów i raporty wektoryzacji. Zestawić kod maszynowy pętli skanującej i liczbę bajtów przechodzących przez ścieżkę blokową. Oddzielić kompilację z licznikami od pomiarów czasu. Potem powtórzyć na drugim typie maszyny.

1. **Krótkie napisy.** Porównać skanowanie pierwszych 8 i 16 bajtów skalarnie przed przejściem do przetwarzania blokowego. Zbadać długości od 0 do 256, pierwszy i ostatni element dokumentu, gęstość sekwencji ucieczki i długie jednobajtowe teksty. Wybrać wersję po porównaniu całego `json.loads()` na tych samych dokumentach. Odrzucić wariant, jeśli powtarzalnie spowalnia krótkie pola.
2. **Izolacja kosztów.** Zbudować bazę, samą poprawkę importów, samą poprawkę JSON i oba warianty razem. Przeplatać próby rozruchu, trafienia i chybienia w różnych katalogach oraz rzeczywiste importy. Sprawdzić również Windows i tryb `-vv`. Włączyć pełne testy importlib i JSON przed rozważeniem zgłoszenia zmian.
3. **NDJSON.** Rozdzielić koszty alokacji, parsowania i odczytu pól. Sprawdzić warianty 4, 16 i 64 KiB, raportować pamięć na wątek oraz liczbę przejść na domyślny alokator. Osobno zbadać selektywny odczyt przez simdjson On Demand z jawnie określonym zakresem walidacji.
4. **Próg publikacji wyników.** Celem jest co najmniej 10% krótszy czas wybranego rzeczywistego obciążenia w powtarzanych seriach przy zgodności wyników. Przed uogólnieniem sprawdzić konfiguracje z PGO i LTO, x86‑64 i ARM64 oraz próbki niezależne od użytych do wyboru algorytmu. Zachować również niekorzystne wyniki.
