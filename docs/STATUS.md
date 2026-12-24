# Stan prac nad wydajnością

- Priorytety, kryteria decyzji i budżet opisuje [plan projektu](PLAN.md).
- Etap 1 zakończony. Cztery bazowe kompilacje, jeden runner, GCC 15.2.0, wspólne x86-64-v3 i standardowy trening PGO. [Wyniki i artefakty](../results/actions/51605568976/).
- PGO bez LTO wydłużyło czas długiego ASCII około 3,94×, z LTO 8,30×. Szerokie Unicode zwolniło około 7,03× i 8,01×. Samo LTO dało tu czasy bliskie bazie. Kod skanera zawierał 119 wierszy z `ymm` lub `zmm` w obu kompilacjach bez PGO i zero w obu kompilacjach z PGO.
- PGO+LTO skróciło czas krótkich pól o 25,00% i liczb o 14,21%. Twitter zwolnił o 1,96%. Każde porównanie zgodności przeszło 30 160 przypadków.
- Izolacja w jednym interpreterze potwierdziła wpływ profilu nawet bez LTO i bez `-fno-semantic-interposition`. Kod pętli używał 32-bajtowych wektorów bez profilu. Z profilem GCC zgłosił nieobsługiwany przepływ sterowania. Długie ASCII zwolniło 3,53×, szerokie Unicode 6,18×. Sama flaga zmieniła te dwa czasy o mniej niż 1%. [Eksperyment modułu](../results/actions/51612845344/).
- Następny krok to porównanie obecnej łatki dekodera z bazą przy tych samych flagach profilowych. Dodajemy osobny dokument dwubajtowego Unicode i drugi rzeczywisty korpus przed doborem progu. Równolegle możliwa jest mała reprodukcja GCC na podstawie stanu pętli przed wektoryzacją.
- Przejrzano nowy commit drugiej gałęzi. Plan obejmuje teraz osobne obciążenia Unicode, diagnostykę z właściwej fazy kompilacji oraz test unieważnienia wersji LOAD_ATTR. [Recenzja i próby](ARENA_PLAN_REVIEW.md).
- Do wznowienia pracy wystarczy ten plik i raport bieżącego eksperymentu. Pełne logi i deasemblację czytamy tylko przy analizie konkretnej różnicy. Do dwóch prototypów na hipotezę. Rust i Rayon przygotowują dane oraz analizują wyniki. Pomiary wariantów wykonujemy kolejno.
