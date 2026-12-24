# Stan prac nad wydajnością

- Priorytety, warunki zakończenia i budżet opisuje [plan projektu](PLAN.md).
- Bieżący etap to cztery bazowe kompilacje CPythona na jednym runnerze. Używamy GCC 15.2, wspólnego celu x86-64-v3 i tego samego standardowego treningu PGO.
- Pierwszy pomiar i artefakty są w [GitHub Actions](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51605568976). Wersja eksperymentu to `4142305`.
- Warianty porównują opcje konfiguracyjne CPythona. Włączenie PGO w konfiguracji dodaje również `-fno-semantic-interposition`. Pełne polecenia budowania pozwolą sprawdzić, które flagi trafiły do modułu.
- Historyczne 8,30× pochodzi z porównania osobnych runnerów. Aktualne próbki mają zweryfikować tę różnicę w lepiej kontrolowanych warunkach.
- Do wznowienia pracy wystarczy ten plik i wskazane podsumowanie ostatniego przebiegu. Pełne logi i deasemblację czytamy tylko przy analizie konkretnej różnicy. Narzędzia pomiarowe i raportujące rozwijamy w Rust z Rayonem.
