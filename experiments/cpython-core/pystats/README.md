# Liczniki specjalizacji LOAD_ATTR

Każdy proces przygotowuje dane i rozgrzewa jedną funkcję obciążenia. Po rozgrzaniu włącza oraz zeruje liczniki, wykonuje obciążenie i wyłącza zbieranie statystyk. Dane odczytuje z `_opcode.get_specialization_stats()`. Próby syntetyczne mają po 256 tys. odczytów jednego pola `obj.x` i zmieniają układ czterech klas. Warianty pyperformance pokazują liczniki dla całego mierzonego fragmentu programu. Obejmują odczyty pól i metod, więc do przypisania kosztu konkretnemu miejscu wymagają osobnego pomiaru. Liczniki `hit`, `miss`, `deferred` i `deopt` mają różne znaczenie. Nie należy traktować każdego `miss` jako trwałego wyłączenia specjalizacji.

Kompilację diagnostyczną wykonano na GCC 14.2.0 z wyłączoną optymalizacją kodu C. Wyniki służą do liczenia trafień i chybień. Czasy wykonania wymagają oddzielnej kompilacji.

## Odtworzenie pomiarów

Ustaw `CPYTHON_SRC` na źródła CPythona w commicie `e67114d12f1301e507ca75b86ab199cafaa92c41`. Ustaw `STAT_BUILD` na pusty katalog kompilacji, a `PROBE` na pełną ścieżkę do `attribute_stats.py`. Ustaw `PYPERF_SRC` na kod pyperf z commitu `ddb748a44d766dac28b2b1fa570c64503bbec82c`. `BENCHMARKS` to katalog `pyperformance/data-files/benchmarks` w pyperformance z commitu `726183e030a9e6f6bc6011854960297986dc9684`.

```bash
cd "$STAT_BUILD"
"$CPYTHON_SRC/configure" --without-ensurepip --enable-pystats
make -j2 CFLAGS='-O0 -g0'
export PYTHONPATH="$PYPERF_SRC" PYTHONHASHSEED=0
for workload in one two four grouped richards richards_super comprehensions deltablue; do
    ./python "$PROBE" "$workload" "$BENCHMARKS"
done
```

## Zebrane liczniki

| Obciążenie | Trafienia | Chybienia | Udane specjalizacje |
| --- | ---: | ---: | ---: |
| Jedna klasa | 256 000 | 0 | 0 |
| Dwie klasy naprzemiennie | 129 219 | 129 219 | 2 438 |
| Cztery klasy naprzemiennie | 65 828 | 193 829 | 3 657 |
| Cztery klasy pogrupowane | 204 000 | 53 000 | 1 000 |
| Richards | 1 734 520 | 1 257 577 | 23 729 |
| Richards z `super()` | 1 734 508 | 1 257 577 | 23 729 |
| Comprehensions | 386 157 | 9 | 2 |
| DeltaBlue | 3 661 584 | 83 696 | 1 580 |

Dwa przebiegi dały identyczne raporty JSONL. Zdarzenie ponownej specjalizacji może ponownie wykonać instrukcję dla jednego dostępu. Suma trafień i chybień może więc przekroczyć liczbę odczytów na poziomie kodu Pythona.

W Richards 782 210 chybień przypada na `LOAD_ATTR_INSTANCE_VALUE`, a 475 367 na `LOAD_ATTR_METHOD_WITH_VALUES`. W DeltaBlue było to odpowiednio 31 921 i 51 775. Comprehensions ma prawie same trafienia i jest użyteczną kontrolą regresji. Liczniki z Richards obejmują cały benchmark. Wskazują kosztowny rodzaj instrukcji, a dobranie dwóch konkretnych typów do pierwszej specjalizacji wymaga jeszcze danych z poszczególnych miejsc odczytu.

[Surowe liczniki LOAD_ATTR](load-attr-stats.jsonl) · [Pełne statystyki interpretera](full-pystats.tar.gz)
