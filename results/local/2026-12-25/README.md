# Pomiary lokalne z 25 grudnia 2026

Kontrola [wersji 2 łatki](../../../deliverables/cpython-json-v2.patch) na jednej
maszynie, bez PGO i bez LTO, wykonana po recenzji projektu. Trzy kompilacje tego
samego commita `e67114d`: `base` (bez łatek), `v1` (`cpython-json.patch`) i `v2`
(`cpython-json-v2.patch`). Metadane, sumy kontrolne korpusów i wersje narzędzi są
w `environment.txt`.

| Plik | Co zawiera |
| --- | --- |
| `bench-endtoend.txt` | `json.loads()` na dziewięciu korpusach, 9 przeplatanych rund, mediana zmiany w parach i liczba wygranych |
| `bench-neutral-corpora.txt` | osobna seria 15 rund na korpusach kontrolnych (liczby, krótkie pola, szerokie Unicode, ucieczki, dokument 187 B) |
| `bench-scanstring.txt` | `deliverables/scanstring_bench.c`: przepustowość i koszt na wartość dla sześciu wariantów skanera oraz fuzz |
| `callcost.txt` | koszt jednego wywołania `scanstring` w jednym procesie (1 B i 64 B) |
| `verify.txt` | 153 728 porównań z `json.decoder.py_scanstring` i sumy kontrolne zrzutów z trzech kompilacji |

Korpusy odtwarza `scripts/make-local-corpora.py`, a serie
`scripts/bench-loads.py` (argumenty i liczbę rund podaje `environment.txt`).

Wyniki są **lokalne i orientacyjne**: maszyna wirtualna z dwoma vCPU, GCC 12.2,
który nie wektoryzuje pętli bazowej wcale. To nie zastępuje serii w Actions na
GCC 15.2 w czterech konfiguracjach PGO i LTO, która jest warunkiem zgłoszenia
zmiany. Interpretację i ograniczenia opisuje
[SCANSTRING_SIMD.md](../../../docs/SCANSTRING_SIMD.md).
