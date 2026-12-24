# Mikrobenchmark kształtów pętli skanujących

Kod w C pochodzi z gałęzi Arena i porównuje wspólną pętlę, osobne pętle według typu danych oraz trzy odmiany skanowania słowami. Próba syntetyczna pomaga wybrać kandydata do pomiaru w CPythonie. [Źródło](https://github.com/peteraangelic-pixel/CPython-json/commit/afcd64a)

```bash
CC=gcc bash experiments/gcc-pgo-repro/run.sh
```

Sterownik tworzy nowy katalog, zachowuje tę samą nazwę programu w obu fazach profilowania i traktuje brak lub niezgodność profilu jako błąd. Weryfikacja obejmuje GCC 14.2. Osobny przebieg na GCC 15.2 jest potrzebny do ustalenia, czy ten mały program odtwarza zmianę wektoryzacji po użyciu profilu. [Wyniki i ograniczenie pierwotnego przebiegu](../../results/actions/51679738578/)
