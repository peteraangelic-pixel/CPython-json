# Skanowanie JSON z osobnymi pętlami Unicode

Eksperymentalna łatka ISO C dla CPythona `e67114d12f1301e507ca75b86ab199cafaa92c41` wydziela osobne pętle dla danych jedno-, dwu- i czterobajtowych i przenosi zgłaszanie błędów poza gorącą pętlę. Jej kod i próba zgodności pochodzą z gałęzi Arena. Próba uruchamia funkcję C `scanstring` w oddzielnym procesie dla każdej biblioteki i sprawdza wyniki oraz wyjątki na granicach napisów. [Łatka źródłowa drugiej gałęzi](https://github.com/peteraangelic-pixel/CPython-json/commit/787167b) · [Zmiana próby zgodności](https://github.com/peteraangelic-pixel/CPython-json/commit/fdb31d6)

Zastosuj `split-scalar.patch` do osobnej kopii przypiętych źródeł. Zbuduj bazę i kandydata z tymi samymi flagami. Sprawdź każdy załadowany moduł przez `test_json` i porównaj je bezpośrednio.

```bash
"$BASE_PYTHON" experiments/cpython-json-split-scalar/parity.py "$BASE_SO" "$SPLIT_SO"
```

[Zweryfikowane wyniki bez PGO i uwagi do profilu](../../results/actions/51679738578/) · [Skrypt istniejącego eksperymentu PGO](../json-scanner-pgo/)
