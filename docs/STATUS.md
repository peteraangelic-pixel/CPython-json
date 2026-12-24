# Stan prac nad wydajnością

- Priorytety, kryteria decyzji i budżet opisuje [plan projektu](PLAN.md).
- Etap 1 zakończony. Cztery bazowe kompilacje, jeden runner, GCC 15.2.0, wspólne x86-64-v3 i standardowy trening PGO. [Wyniki i artefakty](../results/actions/51605568976/).
- PGO bez LTO wydłużyło czas długiego ASCII około 3,94×, z LTO 8,30×. Szerokie Unicode zwolniło około 7,03× i 8,01×. Samo LTO dało tu czasy bliskie bazie. Kod skanera zawierał 119 wierszy z `ymm` lub `zmm` w obu kompilacjach bez PGO i zero w obu kompilacjach z PGO.
- PGO+LTO skróciło czas krótkich pól o 25,00% i liczb o 14,21%. Twitter zwolnił o 1,96%. Każde porównanie zgodności przeszło 30 160 przypadków.
- Następny krok to mała reprodukcja dla GCC na pętli skanera. Osobno sprawdzić profil i `-fno-semantic-interposition`. Później porównać obecną łatkę dekodera z bazą przy tych samych flagach. Długie napisy, krótkie pola i dokumenty pozostają wspólnymi kontrolami.
- Przejrzano nowy commit drugiej gałęzi. Plan obejmuje teraz osobne obciążenia Unicode, diagnostykę z właściwej fazy kompilacji oraz test unieważnienia wersji LOAD_ATTR. [Recenzja i próby](ARENA_PLAN_REVIEW.md).
- Do wznowienia pracy wystarczy ten plik i raport bieżącego eksperymentu. Pełne logi i deasemblację czytamy tylko przy analizie konkretnej różnicy. Do dwóch prototypów na hipotezę. Rust i Rayon przygotowują dane oraz analizują wyniki. Pomiary wariantów wykonujemy kolejno.
