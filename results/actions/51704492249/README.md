# Wersja 2 skanera JSON z PGO i LTO (GCC 15.2.0)

Przebieg [`51704492249`](https://github.com/peteraangelic-pixel/CPython-json/actions/runs/51704492249)
na Ubuntu 26.04.1, GCC 15.2.0, AMD EPYC 9V74, `enable_pgo=1`, `enable_lto=1`,
`variants="main json-v2"`, `run_tests=0`. 12 przeplatanych rund, 30 160 zgodnych
wartości lub pozycji błędu.

To konfiguracja, w której wcześniejszy pomiar wersji 1 dał +76,56% dla długiego
ASCII i +2,06% dla Twittera ([`51539136585`](../51539136585/)). Wersja 2 poprawia
oba wyniki w tej samej konfiguracji: **+89,95%** i **+6,35%**, a do tego nie
przegrywa już niczego w kompilacji bez PGO
([`51704480481`](../51704480481/)).

## `json.loads()`, wariant `json-v2` względem `main`

| Benchmark | Zmiana czasu | IQR | Wygrane | `json-v2` | `main` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `json_ascii_text` | **+89,95%** | 0,32 pp | **12/12** | 8,075 µs | 80,235 µs |
| `json_latin1_text` | **+90,06%** | 0,11 pp | **12/12** | 9,345 µs | 94,020 µs |
| `json_mixed_lengths` | **+81,29%** | 0,32 pp | **12/12** | 68,409 µs | 365,236 µs |
| `json_wide_text` | **+17,36%** | 0,52 pp | **12/12** | 134,589 µs | 163,021 µs |
| `json_escaped_text` | **+8,46%** | 2,78 pp | **12/12** | 139,709 µs | 151,718 µs |
| `json_twitter` | **+6,35%** | 1,45 pp | **12/12** | 2,306 ms | 2,457 ms |
| `json_small` | +2,63% | 1,96 pp | 11/12 | 1,002 µs | 1,025 µs |
| `json_short_fields` | +1,89% | 3,77 pp | 9/12 | 384,124 µs | 393,019 µs |
| `json_numbers` | −0,25% | 1,21 pp | 6/12 | 627,305 µs | 624,731 µs |
| `startup_default` | −0,54% | 1,57 pp | 4/12 | 8,682 ms | 8,634 ms |
| `startup_no_site` | −0,10% | 3,05 pp | 6/12 | 6,468 ms | 6,479 ms |
| `import_missing` | −0,22% | 0,63 pp | 5/12 | 2,800 µs | 2,792 µs |

## Ten sam proces (`paired`)

| Benchmark | Zmiana czasu | IQR | Wygrane |
| --- | ---: | ---: | ---: |
| `json_ascii_text` | **+90,19%** | 0,49 pp | **12/12** |
| `json_latin1_text` | **+90,32%** | 0,11 pp | **12/12** |
| `json_mixed_lengths` | **+80,84%** | 0,28 pp | **12/12** |
| `json_wide_text` | **+17,55%** | 0,23 pp | **12/12** |
| `json_escaped_text` | **+8,71%** | 1,45 pp | **12/12** |
| `json_twitter` | **+5,52%** | 2,58 pp | **12/12** |
| `json_small` | +2,42% | 0,54 pp | **12/12** |
| `json_short_fields` | +2,07% | 1,06 pp | 11/12 |
| `json_numbers` | **−3,51%** | 1,21 pp | **0/12** |

## Otwarte punkty

- **`json_numbers` w `paired`: −3,51%, 0/12.** Korpus nie zawiera napisów, więc
  to nie jest koszt skanera, tylko efekt układu kodu i rozmiaru
  `scanstring_unicode` po zmianie (funkcja pomocnicza jest poza linią i ma
  0x959 B zamiast 0x99d w bazie). W `bench` ten sam korpus dał −0,25% (6/12).
  Przed PR trzeba to rozstrzygnąć: powtórzyć na drugim runnerze albo sprawdzić
  wariant, w którym funkcja pomocnicza trafia do osobnej jednostki kompilacji.
- **`json_wide_text` +17,36%, 12/12** mimo że łatka nie dotyka ścieżki 2- i 4-
  bajtowej. Najprawdopodobniej mniejszy `scanstring_unicode` po wyprowadzeniu
  pętli blokowej; wymaga potwierdzenia, bo taki wynik może też zniknąć przy
  innej wersji kompilatora.
- Obie serie na x86-64. Ścieżka NEON (wersja 3) czeka na
  [workflow ARM64](../../../.github/workflows/arm64.yml), który wymaga pliku na
  gałęzi domyślnej.

Surowe adnotacje: [`annotations.txt`](annotations.txt).
