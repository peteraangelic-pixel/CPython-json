# Wersja 2 skanera JSON bez PGO (GCC 15.2.0)

Przebieg [`51704480481`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51704480481)
na Ubuntu 26.04.1, GCC 15.2.0, Intel Xeon 6973P-C, `enable_pgo=0`,
`variants="main json-v2"`, `run_tests=0`. 12 przeplatanych rund, 30 160 zgodnych
wartości lub pozycji błędu (`check-json-v2.txt`).

Pierwszy pomiar wersji 2 w konfiguracji, w której **baza jest już wektoryzowana**:
`vec-main.txt` raportuje pętlę `scanstring_unicode` (505:35) z wektorami
32-bajtowymi, a `vec-json-v2.txt` — bloki od 564, 582 i 633. To odpowiada na
największe ryzyko wersji 2: jawny blok 16 B nie przegrywa z automatyczną
wektoryzacją 32 B, tylko wygrywa.

## `json.loads()`, wariant `json-v2` względem `main`

| Benchmark | Zmiana czasu | IQR | Wygrane | `json-v2` | `main` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `json_ascii_text` | **+42,93%** | 0,51 pp | **12/12** | 7,878 µs | 13,765 µs |
| `json_latin1_text` | **+41,61%** | 0,77 pp | **12/12** | 9,025 µs | 15,460 µs |
| `json_mixed_lengths` | **+44,66%** | 0,68 pp | **12/12** | 104,855 µs | 188,914 µs |
| `json_escaped_text` | **+17,15%** | 0,77 pp | **12/12** | 135,573 µs | 163,728 µs |
| `json_short_fields` | **+6,47%** | 2,09 pp | **12/12** | 392,060 µs | 419,600 µs |
| `json_numbers` | +0,07% | 2,32 pp | 7/12 | 558,353 µs | 562,402 µs |
| `json_wide_text` | −0,01% | 0,53 pp | 6/12 | 17,204 µs | 17,211 µs |
| `json_small` | −0,37% | 1,04 pp | 3/12 | 0,919 µs | 0,912 µs |
| `json_twitter` | −1,01% | 3,09 pp | 4/12 | 2,278 ms | 2,261 ms |
| `startup_default` | −0,03% | 0,95 pp | 6/12 | 7,799 ms | 7,751 ms |
| `startup_no_site` | −0,05% | 3,76 pp | 6/12 | 5,736 ms | 5,756 ms |
| `import_missing` | −0,82% | 1,42 pp | 4/12 | 1,508 µs | 1,500 µs |

## Ten sam proces (`paired`)

| Benchmark | Zmiana czasu | IQR | Wygrane |
| --- | ---: | ---: | ---: |
| `json_ascii_text` | **+44,53%** | 0,37 pp | **12/12** |
| `json_mixed_lengths` | **+44,48%** | 0,48 pp | **12/12** |
| `json_latin1_text` | **+41,49%** | 0,73 pp | **12/12** |
| `json_escaped_text` | **+17,22%** | 1,56 pp | **12/12** |
| `json_short_fields` | **+6,69%** | 0,64 pp | **12/12** |
| `json_wide_text` | +0,33% | 0,33 pp | 10/12 |
| `json_small` | +0,68% | 1,95 pp | 9/12 |
| `json_numbers` | +0,41% | 0,54 pp | 9/12 |
| `json_twitter` | −0,78% | 3,04 pp | 4/12 |

`json_twitter` i `json_small` są w granicach rozrzutu (IQR 3,04 pp i 1,95 pp).
`json_numbers`, `json_wide_text` oraz rozruch nie zmieniają się istotnie, czyli
zmiana nie kosztuje na ścieżkach, których nie dotyczy.

Surowe adnotacje: [`annotations.txt`](annotations.txt).
