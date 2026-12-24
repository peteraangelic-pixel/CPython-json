# Łatka dekodera JSON przy wspólnych flagach PGO

GCC 15.2.0, AMD EPYC 7763, x86-64-v3 i logiczny CPU 0. Bazowy oraz zmodyfikowany moduł `_json` trenowano osobno na standardowym zestawie PGO z tym samym ziarnem 42. Oba używały `-fno-semantic-interposition`, bez LTO. Pomiary w obrębie 12 przeplatanych par zebrano w dwóch trybach. `json.loads()` używa osobnych procesów z tym samym interpreterem i wybranym modułem. Druga seria ładuje oba moduły w jednym procesie i mierzy `JSONDecoder.decode()`. [Przebieg i pełny artefakt](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51615897471)

| Dane | Oszczędność czasu w `json.loads()` | Wygrane | Oszczędność w jednym procesie |
| --- | ---: | ---: | ---: |
| Długie ASCII | 76,40% | 12/12 | 76,53% |
| Długie Latin-1 | 76,28% | 12/12 | 76,54% |
| Dwubajtowy Unicode BMP | 30,74% | 12/12 | 30,83% |
| Czterobajtowy Unicode | 34,75% | 12/12 | 34,66% |
| Mieszane długości | 54,79% | 12/12 | 54,92% |
| Sekwencje ucieczki | 5,68% | 12/12 | 6,09% |
| Liczby | 3,33% | 11/12 | 3,77% |
| Krótkie pola | 0,15% | 7/12 | 0,34% |
| Twitter | 8,95% | 11/12 | 9,21% |
| Katalog CITM | 3,58% | 10/12 | 6,12% |

Wartości to mediany różnic w parach. W drugim trybie katalog CITM wygrał 7/12 prób, a IQR wyniósł 9,69 punktu procentowego. Stabilniejszy szacunek daje `json.loads()`, z IQR 1,72 pp dla CITM. Na tym runnerze zmiana dla krótkich pól mieściła się w rozrzucie, a oba rzeczywiste dokumenty zyskały.

Oba moduły przeszły `test_json` z 252 uruchomionymi i 3 pominiętymi testami. Przeszło też 10 testów z pliku skanera z rozszerzonymi przypadkami granicznymi. Próba różnicowa potwierdziła 30 160 zgodnych wyników lub pozycji błędu. Kod maszynowy obu skanerów nie zawierał w badanych symbolach odwołań do `ymm` lub `zmm`.

Łatka uruchamia skanowanie słowami dla danych jednobajtowych. Zysk dla dwu- i czterobajtowego Unicode mierzy całe dekodowanie i wymaga wyjaśnienia na poziomie kodu generowanego przez kompilator. Lokalna próba rozpoznawcza na GCC 14.2, z krótszym treningiem `test_json` i dwiema parami, pokazała w jednym procesie około 7% straty dla BMP i 10% dla czterobajtowego Unicode. Wcześniejszy kontrolowany pomiar GCC 15.2 bez PGO też wykazał regresję dla części przypadków. Te ustalenia wyznaczają kontrolę przed zmianą progu lub rekomendacją łatki. [Wyniki bez PGO](../51509057403/) · [Izolacja GCC](https://github.com/peteraangelic-pixel/CPython-json/blob/7a4eaad70656803dcf052e5972f09765837f362f/docs/SCANNER_COMPILERS.md)

[Próbki json.loads](bench.json) · [Próbki we wspólnym procesie](paired.json) · [Metadane i sumy kontrolne](environment.txt) · [Odtworzenie](../../../experiments/json-scanner-pgo/)
