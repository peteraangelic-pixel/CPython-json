# Rozmiar bufora NDJSON na jednym procesorze

Powtórzyłem serię pomiarów drugiego agenta, zmieniając rozmiary bufora 4, 16 i 64 KiB na tym samym Intel Xeon Platinum 8573C. Wszystkie warianty uruchomiłem po kolei na logicznym CPU 1, używając tej samej binarki z GCC 14.2 i tych samych korpusów. Każdy punkt ma osiem rund. Kolejność czterech parserów rotuje w obrębie rozmiaru, a rozmiary przebadano w stałej kolejności. Rozrzut czasu w maszynie wirtualnej ogranicza wnioski o najlepszym rozmiarze.

| Korpus | Bufor | Ponowne parsowanie z domyślnym alokatorem | Skrócenie czasu względem yyjson | Skrócenie czasu względem puli yyjson | Skrócenie czasu względem simdjson DOM |
| --- | ---: | ---: | ---: | ---: | ---: |
| Telemetria | 4 KiB | 0% | +14,34% | +8,48% | +8,95% |
| Telemetria | 16 KiB | 0% | +17,06% | +4,23% | +12,87% |
| Telemetria | 64 KiB | 0% | +7,23% | −1,20% | +0,56% |
| Twitter | 4 KiB | 100% | −12,26% | −8,63% | −65,37% |
| Twitter | 16 KiB | 73% | +5,00% | +4,96% | −60,08% |
| Twitter | 64 KiB | 0% | +3,64% | +0,28% | −48,74% |

Tabela podaje mediany względnej zmiany czasu w parach. Wiersze z małymi różnicami wobec rozrzutu wymagają powtórzenia. W korpusie Twittera simdjson DOM wygrał wszystkie 24 rundy z własnym alokatorem. Przy 4 KiB wszystkie rekordy wywoływały najpierw próbę w buforze, a następnie ponowne parsowanie. Wyeliminowanie powtórzenia przy 64 KiB nadal zostawiało wyraźną różnicę względem simdjson DOM. Wynik dotyczy parserów C i C++.

Wyniki można przeliczyć poleceniem `cargo run --release --locked -- report results/ndjson/arena-controlled/*.csv`. Do odtworzenia kompilacji i korpusu użyj `scripts/native.sh` z przypiętymi zależnościami opisanymi w instrukcji projektu. Ustaw `NDJSON_ROUNDS=8` i kolejno podawaj `SCRATCH_BYTES=4096`, `16384` i `65536`. Zapisuj każdy przebieg w osobnym katalogu, bo skrypt używa stałych nazw plików wynikowych. [Raport](report.txt) · [Metadane i sumy korpusów](environment.txt) · [Instrukcja budowy](../../../deliverables/REPRODUKCJA.md)
