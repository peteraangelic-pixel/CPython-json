# Odczyt atrybutów w CPythonie

## Wniosek

Pierwszy eksperyment powinien objąć odczyt pola przy dwóch naprzemiennych typach obiektów. Na kompilacji rozwojowej mediana ilorazów czasów względem jednego typu wyniosła 1,50 dla dwóch typów oraz 1,67 dla czterech. Pętla kontrolna uzyskała 0,99 oraz 0,95. Te proporcje dotyczą całej pętli z dodawaniem, przy niezmienionym interpreterze. Eksperyment nie określa osiągalnego przyspieszenia.

W badanej rewizji mechanizm LOAD_ATTR_INSTANCE_VALUE sprawdza jedną wersję typu i używa zapisanego przesunięcia pola. Do zbadania jest osobna specjalizacja dla dwóch typów, gdy pole ma to samo przesunięcie. W Python/bytecodes.c w tej specjalizacji pozostaje pięć niewykorzystanych jednostek 16-bitowych. Include/internal/pycore_code.h określa rozmiar pamięci podręcznej na podstawie większej struktury dla metod. Miejsce na kolejną wersję typu może więc już istnieć. To wymaga sprawdzenia z generatorem instrukcji, optymalizatorem drugiego poziomu i modelem synchronizacji.

W Richards metoda isTaskHoldingOrWaiting za każdym razem zaczyna od odczytu self.task_holding. W jednym przebiegu wywołano ją z funkcji schedule 106 604 razy na obiektach czterech klas. W 46 279 przypadkach klasa zmieniła się względem poprzedniego wywołania. receivers.txt zawiera również symulację LRU opartą wyłącznie na kolejności typów. Symulacja pomija strategię ponawiania specjalizacji CPythona. Dwa miejsca zamiast jednego dają w tej symulacji ograniczoną poprawę. Przed zmianą warto zebrać rzeczywiste trafienia i chybienia w kompilacji z --enable-pystats oraz znaleźć inne obciążenia, w tym z dwoma dominującymi typami.

## Pomiary

- CPython rozwojowy e67114d12f1301e507ca75b86ab199cafaa92c41 i wersja 3.14.11 28de0e370c679378fe11ef1de8aecc6df1329e99. Oba zbudowane lokalnie przez configure --without-ensurepip, GCC 14.2.0, bez PGO i LTO. Linux x86-64, Intel Xeon Platinum 8573C, maszyna wirtualna. Pomiary czasu na logicznym CPU 1.
- pyperformance 726183e030a9e6f6bc6011854960297986dc9684 i pyperf ddb748a44d766dac28b2b1fa570c64503bbec82c.
- polymorphism.py używa tej samej odziedziczonej metody i takiej samej wartości pola. Każda kombinacja ma własny obiekt kodu. Każda z trzech sesji na wersję zawiera 12 rund w losowej kolejności po rozgrzaniu. Próbka obejmuje 500 przejść po 1024 obiektach. Wariant blocked grupuje te same obiekty co four według klas. Wskaźnik ns na element pochodzi z czasu CPU całego procesu. Poza mierzoną pętlą zbieramy końcową nazwę instrukcji. Nie jest ona licznikiem chybień.
- timings.txt podaje medianę nanosekund, osobno medianę ilorazów w parach i liczbę wolniejszych prób. Dane są w sześciu plikach CSV. Środowisko współdzielone, trzy sesje na wersję, brak formalnego testu istotności.
- symbols.txt i extra.txt przedstawiają po 12 najczęstszych symboli z dwóch przebiegów każdego zadania na wersji rozwojowej. Próbkowanie przez glibc profil obejmuje kod wykonywalny interpretera, od startu procesu, wraz z przygotowaniem danych. Pomija biblioteki współdzielone i jądro. Niektóre dodatkowe profile zbierano podczas innych prac na maszynie. Wyniki orientacyjne, bez porównywania liczby wykonań. Użyto funkcji z 11 obciążeń pyperformance i syntetycznego przykładu kwargs. Nie są to oficjalne wyniki czasowe pyperformance.
- sites.txt opisuje stan wybranych instrukcji po rozgrzaniu. receivers.txt powstał w osobnej sesji z sys.setprofile. Kodu interpretera nie zmieniono.

## Odtworzenie

Rozpakuj w osobnym katalogu. Zmienna ROOT wskazuje katalog z build/main/python, build/release/python oraz repozytoriami pyperf i pyperformance. Dostosuj numer CPU w razie potrzeby.

```bash
bash measure.sh "$ROOT"
cargo run --release --locked --bin report
export PYTHONPATH="$ROOT/pyperf"
bench="$ROOT/pyperformance/pyperformance/data-files/benchmarks"
"$ROOT/build/main/python" sites.py "$bench"
"$ROOT/build/main/python" receivers.py "$bench"
gcc -shared -fPIC -O2 sample-executable.c -o sample-executable.so -ldl
rustc --edition 2021 -O summarize.rs -o summarize
bash run.sh "$ROOT"
for case in richards nbody comprehensions kwargs; do
    for run in 1 2; do
        taskset -c 1 env CORE_PROFILE_OUT="$case-$run.bin" LD_PRELOAD="$PWD/sample-executable.so" "$ROOT/build/main/python" workloads.py "$case" "$bench" 6
        ./summarize "$ROOT/build/main/python" "$case-$run.bin"
    done
done
```

## Zapisane dane i źródła

- `raw-profiles.tar.gz` zawiera 24 oryginalne pliki próbkowania. Plik `executable-symbols.txt.gz` zawiera tablicę symboli z oryginalnej binarki potrzebną do odtworzenia raportu. Adresy symboli zależą od konkretnej kompilacji. Przy odtwarzaniu pomiarów inną kompilacją należy zebrać nowe próbki i użyć odpowiadającej im binarki.
- Sześć plików CSV zapisuje każdą próbę pętli z atrybutem, metodą i kontrolą. Polecenie `cargo run --release --locked --bin report` w tym katalogu przelicza zapisane wyniki za pomocą Rust i Rayon. Uruchom odtwarzanie pomiarów w kopii katalogu, ponieważ `measure.sh` zapisuje pliki CSV o tych samych nazwach.
- Łączenie słowników z kontrolą powtórzeń analizowano również w nowszym commicie CPythona. [Objects/dictobject.c w 3d3fe01](https://github.com/python/cpython/blob/3d3fe0161a37da0405f2c982ab57939d0a7c4fc6/Objects/dictobject.c#L4431)
- Przegląd GCC obejmował mechanizm wektoryzacji pętli ze wcześniejszym wyjściem. [Kod GCC 15.2.0](https://github.com/gcc-mirror/gcc/blob/releases/gcc-15.2.0/gcc/tree-vect-loop.cc) · [Oficjalne repozytorium](https://gcc.gnu.org/git/gcc.git)

Odtworzenie raportu z oryginalnych próbek w rozpakowanej kopii eksperymentu

```bash
tar -xzf raw-profiles.tar.gz
gzip -dc executable-symbols.txt.gz > executable-symbols.txt
rustc --edition 2021 -O summarize.rs -o summarize
./summarize --symbols executable-symbols.txt *.bin
```
