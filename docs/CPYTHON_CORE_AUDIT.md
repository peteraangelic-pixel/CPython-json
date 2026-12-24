# Audyt wydajności rdzenia CPythona

Analiza objęła profilowanie 11 obciążeń z pyperformance i jednego syntetycznego testu `**kwargs`. Zebrała 10 489 próbek w 24 uruchomieniach. Przegląd kodu skupił się na ścieżkach związanych z wynikami. Sam kod C w katalogach `Python` i `Objects` badanej rewizji liczył 278 636 linii. [Kod eksperymentów, próbki i instrukcje odtworzenia](../experiments/cpython-core/README.md)

## Atrybuty i metody przy zmiennych typach

Tabela pokazuje, o ile wydłużył się czas całej pętli względem jednej klasy na tej samej wersji interpretera. To mediany ilorazów w 36 rundach. Pętla kontrolna wykonywała iterację i dodawanie bez odczytu atrybutu.

| Operacja i układ obiektów | CPython 3.14.11 | CPython 3.16.0a3+dev |
| --- | ---: | ---: |
| Odczyt pola, dwie klasy naprzemiennie | +32% | +50% |
| Odczyt pola, cztery klasy naprzemiennie | +50% | +67% |
| Odczyt pola, cztery klasy pogrupowane | +13% | +22% |
| Wywołanie metody, dwie klasy naprzemiennie | +19% | +32% |
| Wywołanie metody, cztery klasy naprzemiennie | +48% | +40% |
| Pętla kontrolna, cztery klasy naprzemiennie | −1% | −5% |

W badanej rewizji `LOAD_ATTR_INSTANCE_VALUE` sprawdza jedną wersję typu i korzysta z zapisanego przesunięcia pola. Kod tej instrukcji zawiera pięć niewykorzystanych jednostek 16-bitowych. Pierwszy prototyp może sprawdzić, czy warto w nich zapamiętać drugi typ, gdy ma on pole na tym samym przesunięciu. [Instrukcja](https://github.com/python/cpython/blob/e67114d12f1301e507ca75b86ab199cafaa92c41/Python/bytecodes.c#L2888) · [Specjalizacja](https://github.com/python/cpython/blob/e67114d12f1301e507ca75b86ab199cafaa92c41/Python/specialize.c#L653) · [Układ pamięci podręcznej](https://github.com/python/cpython/blob/e67114d12f1301e507ca75b86ab199cafaa92c41/Include/internal/pycore_code.h#L102)

W Richards metoda `isTaskHoldingOrWaiting` została wywołana z `schedule` 106 604 razy na obiektach czterech klas, z 46 279 zmianami klasy między wywołaniami. Symulacja LRU na tej sekwencji daje około 43,4% chybień przy jednym wpisie, 38,4% przy dwóch i cztery chybienia przy czterech. Symulacja zakłada, że o trafieniu decyduje wyłącznie klasa. Kolejny pomiar powinien użyć statystyk faktycznej specjalizacji i uwzględnić obciążenie z dwoma dominującymi typami. [Sekwencja i symulacja](../experiments/cpython-core/receivers.txt)

## Pozostałe obserwacje

| Obszar | Zaobserwowany koszt lub kandydat |
| --- | --- |
| Łączenie słowników | W syntetycznym `target(**left, **right)`, przy dwóch rozłącznych zbiorach 32 kluczy, `unicodekeys_lookup_unicode`, `insertdict` i `_Py_dict_lookup` zajęły łącznie około 38–41% próbek w pliku wykonywalnym. W ścieżce z kontrolą duplikatów po `_PyDict_Contains_KnownHash` dla brakującego klucza `insertdict` ponawia lookup. |
| Małe liczby całkowite | `_PyCompactLong_Add` zajęło 10,2–11,9% próbek w `spectral_norm`. Rozdzielenie kosztu wywołania, konwersji reprezentacji i utworzenia wyniku wymaga osobnego eksperymentu. |
| Liczby zmiennoprzecinkowe | W `nbody` tworzenie `float` i operacje zwalniania tych obiektów zajęły około 16–17% próbek. CPython już korzysta z listy wielokrotnego użytku i optymalizacji części operacji na drugim poziomie wykonania. |
| Dzielenie | Po rozgrzaniu `float /= float` w `Point.normalize` i `int // int` w `spectral_norm` nadal korzystały z ogólnego `BINARY_OP`. Część mieszanych operacji `float` z `int` miała już `BINARY_OP_EXTEND`. |
| Wywołania | Koszt przygotowania i czyszczenia ramek widać m.in. w `deltablue`, `richards` i `raytrace`. |
| Alokacje i GC | Alokacje są widoczne m.in. w `deepcopy` i `float`. Przechodzenie grafu obiektów pojawia się w profilu `float`. |
| Pętla interpretera | `_PyEval_EvalFrameDefault` w obciążeniach pyperformance miała około 36–80% próbek. Symbol obejmuje też funkcje rozwinięte przez kompilator. Przypisanie kosztu konkretnym instrukcjom wymaga szczegółowszego profilowania. |

[Profile bazowe](../experiments/cpython-core/symbols.txt) · [Profile dodatkowe](../experiments/cpython-core/extra.txt) · [Instrukcje po rozgrzaniu](../experiments/cpython-core/sites.txt)
[Liczniki trafień i chybień LOAD_ATTR z osobnej kompilacji CPythona](../experiments/cpython-core/pystats/README.md) · [Prototyp pamięci podręcznej dla dwóch typów i pomiary](../experiments/cpython-core/attribute-cache/README.md)

## Kolejność eksperymentów

1. **Atrybuty.** Na `--enable-pystats` oszacować częstość chybień dla różnych klas. Zmierzyć osobny wariant dla dwóch typów z tym samym przesunięciem pola. Sprawdzić ścieżkę jednego typu, dziedziczenie, zmiany klas i deskryptorów, unieważnianie pamięci podręcznej i wariant bez GIL.
2. **Słowniki.** Sprawdzić, czy można uniknąć ponownego szukania brakującego klucza, zaczynając od połączonych tablic i dokładnych kluczy `str`. Sprawdzić wykrywanie duplikatów, kolejność, obserwatorów słownika, wywołania porównań z efektami ubocznymi i synchronizację.
3. **Małe `int`.** Sprawdzić, ile z kosztu arytmetyki znika już po PGO i LTO. Zmierzyć przypadki wyników z pamięci podręcznej, nowych obiektów i przejścia na dłuższą reprezentację.
4. **Tymczasowe `float`.** Zmierzyć czas tworzenia i zwalniania obiektów dla obliczeń o różnych wzorcach. Uwzględnić istniejącą optymalizację ponownego użycia obiektów w drugim poziomie.
5. **Dzielenie.** Porównać dedykowane ścieżki dla dokładnych typów, z testami zera, znaku dla dzielenia całkowitego oraz NaN, nieskończoności i zera ze znakiem dla `float`.

W dalszym audycie warto objąć także listy, Unicode, klasy, alokator, GC, optymalizator i JIT. Porównania powinny używać tej samej rewizji CPythona i flag dla bazy i kandydata, prowadzić pomiary wydajności szeregowo oraz raportować wyniki z PGO i LTO, z GCC i Clang, na x86-64 i ARM64. Rust z Rayonem nadaje się do generowania danych i analizy równoległej. Zmiany w interpreterze pozostają w C. Wyniki z konkretnych operacji należy zestawiać z czasem pełnych obciążeń, w tym testami nieużytymi do wyboru optymalizacji.

Zyski 10–30% dla wybranej operacji i 5–10% dla wybranego obciążenia są celami roboczymi. Powtarzalny zysk 3–5% dla szerokiego zestawu pyperformance byłby wartościowym wynikiem. Wpływ na aplikacje AI zależy od czasu spędzanego w interpreterze oraz w kodzie natywnym i na GPU. Dotychczasowy audyt zmierzył koszty na niezmodyfikowanym interpreterze.

## Wcześniejsze prace
[Przegląd wszystkich commitów drugiego agenta i połączony plan](ARENA_REVIEW.md)

- [JSON i GCC. Kontrolowane eksperymenty, skrypty, flagi, raporty wektoryzacji i pomiary](https://github.com/peteraangelic-pixel/CPython-json/blob/7a4eaad70656803dcf052e5972f09765837f362f/docs/SCANNER_COMPILERS.md)
- [Importy. Weryfikacja poprawki z PGO i LTO](https://github.com/peteraangelic-pixel/CPython-json/tree/7a4eaad70656803dcf052e5972f09765837f362f/results/actions/51522950779)
- [Weryfikacja najnowszego eksperymentu JSON z gałęzi arena, dane i kod maszynowy](../results/actions/51539136585/README.md)
- [V8. Pierwotny pomiar i sprawdzenie szybkiej ścieżki w nowszym silniku](../results/v8/fast-path/README.md)
- [Dodatkowe porównanie PGO i LTO oraz pierwszy pomiar V8 w Actions](https://github.com/peteraangelic-pixel/CPython-json/blob/a1b0673/REVIEW.md)
- [V8 i NDJSON. Plan, kod i wyniki wcześniejszych eksperymentów](https://github.com/peteraangelic-pixel/CPython-json/tree/f82499e)
- [JSON, importy i NDJSON. Pierwsze łatki, wyniki i recenzja](../REVIEW.md)
