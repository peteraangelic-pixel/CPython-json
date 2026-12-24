# JSON w V8 po wprowadzeniu szybkiej ścieżki serializacji

Punktem wyjścia był eksperyment drugiego agenta, w którym serializacja `wide_text` trwała 12,56 razy dłużej od parsowania przy użyciu Node.js 24.24.0 z V8 13.6.233.17-node.66. Na tej binarce flaga `--json-stringify-fast-path` jest domyślnie wyłączona. Zespół V8 udostępnił nową ścieżkę od V8 13.8. Opisuje m.in. skanowanie znaków wymagających ucieczki przez SIMD w długich napisach i SWAR w krótkich, osobne ścieżki dla napisów jedno- i dwubajtowych oraz unikanie sprawdzania tych samych kluczy w obiektach o identycznym kształcie. [Pierwszy pomiar](../../actions/51524183047/) · [Opis implementacji zespołu V8](https://v8.dev/blog/json-stringify)

## Metoda

- Node.js 24.24.0 z V8 13.6.233.17-node.66 oraz Node.js 26.15.1 z V8 14.6.202.34-node.59. Gotowe binarki `node-linux-x64` mają przypięte wersje i SHA-256 w `environment.txt`.
- Jeden Intel Xeon Platinum 8573C, procesy przypisane do CPU 1, po 12 przeplatanych rund AB/BA na próbkę. Sterownik w Rust uruchamia osobne procesy Node.js i korzysta z tych samych danych co w Actions. Pomiary serializacji pomijają odczyt dokumentu i utworzenie obiektu.
- W drugiej serii użyto tej samej binarki Node.js 26.15.1, jawnie wyłączając i włączając ścieżkę. Pomiar `JSON.parse` na `wide_text` służył jako kontrola.
- Wartości procentowe w raportach to mediana skrócenia czasu liczona parami. Kolumny z czasami podają osobne mediany. Każdy worker sprawdza powtarzalność własnego wyniku serializacji. Nie przeprowadzono pełnego zestawu testów zgodności V8.

[Metadane](environment.txt) · [Sterownik Rust i worker](https://github.com/peteraangelic-pixel/CPython-json/tree/7a4eaad70656803dcf052e5972f09765837f362f) · [Próbka twitter.json](https://github.com/simdjson/simdjson/blob/980f2ad3afb12729157b44ed33d2bac41b67b54b/jsonexamples/twitter.json)

## Wyniki

| Dane | Node 26.15.1 względem 24.24.0, domyślne flagi | Node 26.15.1, włączenie szybkiej ścieżki |
| --- | ---: | ---: |
| `stringify`, długie ASCII | +77,90% | +62,29% |
| `stringify`, długie Latin-1 | +78,69% | +65,35% |
| `stringify`, mieszane długości | +74,93% | +59,80% |
| `stringify`, `twitter.json` | +77,34% | +40,30% |
| `stringify`, `wide_text` | +74,30% | +13,77% |
| `stringify`, sekwencje ucieczki | +23,05% | −12,64% |
| `parse`, `wide_text` | −96,22% | +6,68% |

Na lokalnym runnerze mediana serializacji `wide_text` spadła z 542,0 do 140,4 µs przy zmianie wersji i z 160,1 do 139,0 µs przy zmianie flagi. Oba porównania dały 12 wygranych rund. Dla `twitter.json` zmiana flagi dała 12 wygranych i spadek mediany z 1,159 ms do 0,688 ms. Próbka z sekwencjami ucieczki wygrała 3 z 12 rund po zmianie flagi i wymaga powtórzenia na kolejnej maszynie. Wynik między wydaniami obejmuje także inne zmiany Node.js i V8. W tej serii parsowanie `wide_text` trwało w nowszej wersji prawie dwa razy dłużej. Przyczyna tej różnicy pozostaje otwarta. Kontrola parsowania w porównaniu flag miała IQR 11,47 punktu procentowego.

[Próbki obu wersji](versions.json) · [Raport porównania wersji](versions.txt) · [Próbki z przełączania flagi](fastpath.json) · [Raport porównania flag](fastpath.txt)

## Co przenieść do CPythona

Najbliższy eksperyment dla JSON to specjalizacja według długości i reprezentacji Unicode. Dla krótkich napisów zmierzyć proste skanowanie skalarne, dla długich napisów jednobajtowych porównać obecną ścieżkę SWAR z pętlą przyjazną autowektoryzacji. Dla sekwencji ucieczki i szerszego Unicode mierzyć koszt przejścia na obsługę ogólną. Oceniać całe wywołanie `json.loads()` na krótkich polach, mieszanych długościach i rzeczywistych dokumentach. V8 opisał swoją optymalizację serializacji. W CPythonie te pomiary dotyczyłyby dekodera.

Odkrycie związane z kompilacją dotyczyło CPythona i GCC 15.2. W kodzie maszynowym bazowego skanera z Actions z PGO i LTO brakuje instrukcji wektorowych obecnych w przebiegu bez PGO. Wpływ samych flag można sprawdzić na jednym runnerze w czterech wariantach z osobnymi i łączonymi flagami oraz bez nich. Ustalić jeden cel ISA, wspólną rewizję i ten sam program treningowy dla obu kompilacji PGO. W każdej konfiguracji porównać bazę z łatką oraz sprawdzić kod maszynowy mierzonego modułu. Do porównań rdzenia stosować tę samą zasadę izolowania zmian konfiguracji. [Wyniki CPythona, flagi i kod maszynowy](../../actions/51539136585/)

## Odtworzenie pomiarów

Zbudować sterownik z commitu podanego w metadanych. W katalogu tego checkoutu ustawić `TWITTER` na ścieżkę do przypiętej próbki, `NODE24` i `NODE26` na ścieżki bezwzględne do binarek, a `OUT` na katalog wyników poza repozytorium. Dostosować numer CPU.

```bash
cargo build --release --locked
mkdir -p "$OUT"
export LAB_ROUNDS=12 RAYON_NUM_THREADS=1
lab=target/release/cpython-json-lab
taskset -c 1 "$lab" v8 "$TWITTER" "$OUT/versions.json" "$NODE24" "$NODE26"
export NODE26
for state in off on; do
  flag=--json-stringify-fast-path
  if [[ "$state" == off ]]; then
    flag=--no-json-stringify-fast-path
  fi
  printf '#!/usr/bin/env bash\nexec "$NODE26" %s "$@"\n' "$flag" > "$OUT/$state"
  chmod +x "$OUT/$state"
done
export LAB_ONLY=v8_stringify_ascii_text,v8_stringify_escaped_text,v8_stringify_latin1_text,v8_stringify_mixed_lengths,v8_stringify_numbers,v8_stringify_short_fields,v8_stringify_small,v8_stringify_twitter,v8_stringify_wide_text,v8_parse_wide_text
taskset -c 1 "$lab" v8 "$TWITTER" "$OUT/fastpath.json" "$OUT/off" "$OUT/on"
```
