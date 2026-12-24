# Kontrola przypadków brzegowych FileFinder

Porównano lokalne kompilacje CPythona w rewizji `e67114d12f1301e507ca75b86ab199cafaa92c41` z GCC 14.2 na Linuksie. Kandydat miał istniejące łatki importlib i JSON. Próbnik korzysta wyłącznie z importlib.

Wersje zgodziły się dla źródła, pliku `.pyc` bez źródła, pakietu, pakietu przestrzeni nazw, importów z Unicode, różnicy wielkości liter i dwóch przypadków NUL. Domyślna szczegółowość i `-v` nie drukowały śladów badanych prób na brakującym module. `-vv` zgłaszało obie brakujące ścieżki w każdej wersji.

W implementacji POSIX `_path_join()` łączy napisy i zachowuje osadzony NUL. Nazwa modułu z NUL dała `None` w obu wersjach. Ścieżka katalogu z NUL dała identyczny `ValueError` w `stat` przed sprawdzaniem sufiksów. Próba dotyczy Linuksa. Łatka zachowuje wariant budujący pełną ścieżkę na Windows dla brakującego sufiksu, a testów tej platformy jeszcze nie wykonano.

[Wyniki](observations.txt) · [Łatka importlib](../../../deliverables/cpython-import.patch) · [Pomiar z PGO i LTO](../../../results/actions/51522950779/)

## Uruchomienie

Ustaw `BASE_PYTHON` i `CANDIDATE_PYTHON` na pełne ścieżki do dwóch odpowiadających sobie kompilacji. Zapisz wyniki osobno dla każdego poziomu szczegółowości.

```bash
for level in 0 1 2; do
    flags=()
    if [[ "$level" == 1 ]]; then flags=(-v); fi
    if [[ "$level" == 2 ]]; then flags=(-vv); fi
    "$BASE_PYTHON" "${flags[@]}" filefinder_cases.py > "base-$level.txt" 2> "base-$level.stderr"
    "$CANDIDATE_PYTHON" "${flags[@]}" filefinder_cases.py > "candidate-$level.txt" 2> "candidate-$level.stderr"
    diff -u "base-$level.txt" "candidate-$level.txt"
    grep -Ec '^# trying .*/missing\.(py|pyc)$' "base-$level.stderr" "candidate-$level.stderr" || true
done
```
