# Eksperyment z odczytem atrybutu dla dwóch typów

Prototyp dodaje instrukcję `LOAD_ATTR_INSTANCE_VALUE_TWO_TYPES` do przypiętej rewizji CPythona. Przy ponownej specjalizacji odczyt pola instancji może zachować dotychczasową wersję typu i dopisać nową. Oba typy muszą mieć pole pod tym samym przesunięciem w obiekcie. Wpisy mieszczą się w istniejącym miejscu zarezerwowanym dla pamięci podręcznej `LOAD_ATTR`. Instrukcja sprawdza wersję typu i ważność danych instancji. Trzeci typ może spowodować powrót do zwykłej specjalizacji jednego typu.

Zakres prototypu obejmuje pierwszy poziom interpretera w kompilacji z GIL i odczyty pól przechowywanych bezpośrednio w instancji. Osobny test sprawdza użycie nowej instrukcji, działanie po ustawieniu deskryptora i usunięciu pola oraz odczyt obiektów o różnych przesunięciach tego samego pola.

[Łatka źródłowa](two-types.patch) · [Dane z liczników bazowego interpretera](../pystats/)

## Odtworzenie

Ustaw `CPYTHON_SRC` na osobną kopię źródeł CPythona w commicie `e67114d12f1301e507ca75b86ab199cafaa92c41`, `BASE_PYTHON` na pełną ścieżkę do zbudowanego bazowego interpretera, `CANDIDATE_BUILD` na pusty katalog kompilacji oraz `EXPERIMENT` na pełną ścieżkę do katalogu z tym plikiem. Użyj tego samego kompilatora i flag do obu kompilacji.

```bash
git -C "$CPYTHON_SRC" apply "$EXPERIMENT/two-types.patch"
cd "$CANDIDATE_BUILD"
"$CPYTHON_SRC/configure" --without-ensurepip
make regen-cases PYTHON_FOR_REGEN="$BASE_PYTHON"
make -j2
./python -m test -j2 test_opcache test_descr test_dis test_class test_sys_settrace test_monitoring
```

Ustaw `PYTHONPATH` na ścieżkę do źródeł pyperf. `BENCHMARKS` powinno wskazywać katalog `pyperformance/data-files/benchmarks` z przypiętego commitu opisanego w [instrukcji liczników](../pystats/README.md). `OUT` wskazuje ścieżkę wyjściowego CSV poza repozytorium.

```bash
cd "$EXPERIMENT/.."
cargo build --release --locked --bin bench-attributes
RAYON_NUM_THREADS=2 taskset -c 1 target/release/bench-attributes \
    "$BASE_PYTHON" "$CANDIDATE_BUILD/python" "$BENCHMARKS" "$OUT"
```

Sterownik w Rust uruchamia osobny proces dla każdego wariantu. Wykonuje 12 rund, zmienia kolejność bazy i kandydata oraz przesuwa kolejność obciążeń. Każda próba mierzy czas CPU rozgrzanej pętli przez co najmniej 100 ms. Rayon równolegle podsumowuje przypadki po zebraniu wszystkich próbek.

## Wyniki dwóch serii

Porównano kompilację bazową i kandydata z GCC 14.2.0, `-O3`, z GIL, bez PGO i LTO. Obie kompilacje miały ten sam plik `pyconfig.h`. Próby przypięto do jednego logicznego procesora w maszynie wirtualnej. Procent oznacza medianę skrócenia czasu w parach. Wartości ujemne oznaczają spowolnienie.

| Obciążenie | Pierwsza seria | Druga seria | Wygrane rundy łącznie |
| --- | ---: | ---: | ---: |
| Jedna klasa | −3,56% | −8,85% | 8/24 |
| Dwie klasy naprzemiennie | +32,81% | +30,44% | 24/24 |
| Cztery klasy naprzemiennie | +5,05% | +5,14% | 18/24 |
| Cztery klasy pogrupowane | −4,45% | −6,43% | 6/24 |
| Richards | +6,44% | +1,80% | 15/24 |
| Richards z `super()` | +3,10% | −2,08% | 14/24 |
| Comprehensions | +0,76% | −2,90% | 12/24 |
| DeltaBlue | −7,72% | −3,99% | 3/24 |

W obu seriach dwie naprzemienne klasy korzystały z nowej instrukcji w każdej próbie kandydata. Jedna klasa zawsze korzystała z dotychczasowej instrukcji. Sam wynik pomiaru czasu nie pozwala ustalić, czy jej spowolnienie wynika z układu kodu maszynowego, warunków pomiaru czy innej zmiany po kompilacji. Dla Richards różnice były mniejsze od rozrzutu prób. Kandydat przeszedł sześć zestawów testów, łącznie 1003 uruchomienia i pięć pominięć zgłoszonych przez zestaw.

Wariant jest przeznaczony do dalszych eksperymentów. Przed rozważeniem szerszego użycia trzeba potwierdzić zachowanie przy jednej klasie, wyjaśnić wynik DeltaBlue i ustalić kryterium włączania drugiej wersji, gdy typy tworzą serie lub nie mieszczą się w dwóch wpisach. Kontrolą przydatną do izolowania układu kodu będzie kompilacja zawierająca nową instrukcję z wyłączonym wyborem jej przez specjalizator. Krokiem kończącym ocenę powinien być przebieg z PGO i LTO.

[Seria 1](samples.csv) · [Raport 1](report.txt) · [Seria 2](repeat.csv) · [Raport 2](repeat-report.txt) · [Metadane](environment.txt) · [Wynik testów](test.log)

## Dodatkowa kontrola oficjalnymi skryptami pyperformance

Uruchomiono skrypty `bm_deltablue/run_benchmark.py` i `bm_richards/run_benchmark.py` z opcjami `--affinity 1 --processes 5 --warmups 3 --values 4 --min-time 0.06`. Najpierw zmierzono bazę dla DeltaBlue, a kandydata dla Richards. Pomiary pokazują średnią czasu wraz z odchyleniem standardowym.

| Obciążenie | Baza | Kandydat | Ocena pyperf |
| --- | ---: | ---: | --- |
| DeltaBlue | 3,99 ± 0,24 ms | 3,96 ± 0,21 ms | Różnica nieistotna |
| Richards | 64,0 ± 5,9 ms | 60,6 ± 3,7 ms | 1,06× szybciej |

Pyperf ostrzegł o rozrzucie w obu obciążeniach. Wynik DeltaBlue z pierwszych dwóch serii pozostaje sygnałem do sprawdzenia. Richards ma dodatni wynik w obu sposobach pomiaru, którego wielkość wymaga dalszych powtórzeń.

[Porównanie DeltaBlue](pyperf-deltablue.txt) · [Porównanie Richards](pyperf-richards.txt)

## Sprawdzenie unieważnionego wpisu

Próba `stale_version_probe.py` rozgrzewa jeden typ, zmienia jego klasę przed awansem do dwóch typów i sprawdza poprawność odczytów przed ponownym rozgrzaniem. Uruchom ją raz bazą i raz zbudowanym prototypem.

```bash
"$BASE_PYTHON" "$EXPERIMENT/stale_version_probe.py"
"$CANDIDATE_BUILD/python" "$EXPERIMENT/stale_version_probe.py"
gcc -std=c11 -DPy_BUILD_CORE -I"$CANDIDATE_BUILD" -I"$CPYTHON_SRC/Include" \
    -I"$CPYTHON_SRC/Include/internal" -fsyntax-only "$EXPERIMENT/cache_layout_probe.c"
```

[Zapis próby](stale_version_probe.txt) · [Ocena wyniku](../../../docs/ARENA_PLAN_REVIEW.md)
