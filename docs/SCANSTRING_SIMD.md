# Skaner napisów JSON: wersja 2 łatki

Dokument opisuje `deliverables/cpython-json-v2.patch` (x86-64) oraz
`deliverables/cpython-json-v3.patch`, który dodaje ścieżkę AArch64/NEON i na x86-64
jest identyczny z wersją 2. Obie zastępują
[`cpython-json.patch`](../deliverables/cpython-json.patch); wersja pierwsza pozostaje
w repozytorium jako zapis próby i punkt odniesienia w tabelach poniżej.

## Co robi łatka

`scanstring_unicode` w `Modules/_json.c` szuka końca fragmentu napisu: cudzysłowu,
odwrotnego ukośnika albo, w trybie `strict`, bajtu poniżej `0x20`. W wersji bazowej
jest to pętla po jednym bajcie, którą kompilator *może* zwektoryzować. Wersja 2
zastępuje ją jawną pętlą blokową:

- 16 bajtów naraz przez SSE2 (`_mm_cmpeq_epi8`, `_mm_subs_epu8` dla znaków kontrolnych),
  a pozycję trafienia wskazuje `_mm_movemask_epi8` razem z `ctz`;
- na AArch64 (wersja 3) 16 bajtów przez NEON (`vceqq_u8`, `vcleq_u8`), obecność
  trafienia przez `vmaxvq_u8`, a pozycję przez najniższy ustawiony bajt obu połówek
  64-bitowych;
- na platformach bez SSE2, oraz dla reszty krótszej niż 16 bajtów, 8-bajtowy SWAR,
  który również **wskazuje** bajt przez `ctz`, a nie tylko wykrywa blok;
- każdy szeroki odczyt jest ograniczony liczbą pozostałych bajtów (`len - next >= 16`
  lub `>= 8`), więc skan nigdy nie wychodzi poza obiekt `str` i nie wymaga paddingu;
- funkcja pomocnicza jest `Py_NO_INLINE`, żeby nie zmieniać rejestrów i układu
  ścieżek 2- i 4-bajtowych tego samego `scanstring_unicode`.

Klucze obiektów i fragmenty po pierwszej sekwencji ucieczki korzystają z tej samej
ścieżki. Wersja pierwsza wyłączała je obie.

## Dlaczego wersja 1 spowalniała krótkie pola

Dwa niezależne powody, oba zmierzone:

1. **Blok bez wskazania bajtu.** Wersja 1 pomija tylko całe bezpieczne słowa, a potem
   pozwala pętli skalarnej przejść przez słowo, w którym było trafienie. Dla wartości
   8-bajtowej płaci się więc i test bloku, i do ośmiu iteracji pętli skalarnej.
   W `deliverables/scanstring_bench.c`: 5,44 ns/wartość dla pętli bazowej, 6,65 ns
   dla wersji 1, 4,85 ns dla SWAR z `ctz`, 2,06 ns dla SSE2.
2. **Inlining.** Wersja 2 bez `Py_NO_INLINE` rosła z 0x99d do 0xbbb bajtów funkcji
   `scanstring_unicode`. Na korpusie z samymi napisami 4-bajtowymi (którego łatka nie
   dotyka) dało to **−39,4%** i 0/9 wygranych. Sam atrybut `Py_NO_INLINE` wrócił do
   +0,1% i rozmiaru 0x959. To koszt układu kodu, nie algorytmu, i dlatego każdy wariant
   trzeba mierzyć także na korpusach, których nie dotyka.

## Pomiary lokalne

Maszyna: Intel Xeon 2,60 GHz (VM, 2 vCPU), GCC 12.2.0, `-O3`, **bez PGO i bez LTO**,
CPython `e67114d` (`3.16.0a3+dev`), proces przypięty do jednego CPU (`taskset -c 1`),
przeplatane rundy AB/BA, mediana procentowej zmiany w parach.

### Koniec do końca: `json.loads()`, 9 rund

| Korpus | baza | wersja 1 | **wersja 2** |
| --- | ---: | ---: | ---: |
| długi napis ASCII (80 kB) | 51,8 µs | 22,6 µs (+56,5%, 9/9) | **9,1 µs (+82,6%, 9/9)** |
| długi napis Latin-1 (100 kB) | 33,2 µs | 14,9 µs (+55,1%, 9/9) | **6,2 µs (+81,4%, 9/9)** |
| wartości 0–256 B (192 kB) | 181,4 µs | 117,9 µs (+35,9%, 9/9) | **79,9 µs (+56,9%, 9/9)** |
| długie klucze obiektu (80 kB) | 139,7 µs | 138,8 µs (+0,4%, 5/9) | **92,3 µs (+33,3%, 9/9)** |
| tekst z wieloma ucieczkami (70 kB) | 196,3 µs | 209,2 µs (**−6,1%**, 1/9) | **181,5 µs (+7,3%, 15/15)** |
| wiele krótkich pól (168 kB) | 1246,0 µs | 1215,4 µs (+1,6%, 5/9) | **1201,5 µs (+3,2%, 9/9)** |
| same liczby (111 kB) | 661,6 µs | 637,2 µs (+3,9%) | 665,0 µs (−0,4%, 4/15) |
| szerokie Unicode (80 kB) | 15,4 µs | 15,4 µs (−0,1%) | 15,4 µs (+0,1%, 5/9) |
| dokument 187 B | 2,5 µs | 2,5 µs | 2,6 µs (−2,2%, 5/15) |

Pozycje neutralne potwierdzono osobną serią 15 rund. Dokument 187 B jest w granicach
rozrzutu i **zmienia znak między sesjami** (−3,66% w jednej, −2,20% w drugiej, +1,33%
w trzeciej, różnica bezwzględna 0,1 µs). Pomiar w jednym procesie rozstrzyga, że nie
jest to koszt wywołania: `json.decoder.scanstring` na wartości 1-bajtowej kosztuje
122,9 ns z wersją 2 i 127,9 ns w bazie, a na wartości 64-bajtowej 143,6 ns wobec
169,7 ns (`results/local/2026-12-25/callcost.txt`).

### Sam skaner: `deliverables/scanstring_bench.c`

| Wariant | długi napis | wartość 8 B | wartość 40 B |
| --- | ---: | ---: | ---: |
| pętla bazowa (skalarna, GCC 12) | 1,7 GB/s | 5,44 ns | 7,28 ns |
| wersja 1 (8 B, próg 32, bez `ctz`) | 4,6 GB/s | 6,65 ns | 7,38 ns |
| 8 B + `ctz` (wariant przenośny wersji 2) | 4,6 GB/s | 4,85 ns | 6,01 ns |
| **SSE2 16 B + `ctz` (wersja 2)** | **17,4 GB/s** | **2,06 ns** | **2,62 ns** |
| AVX2 32 B (`-march=native`, informacyjnie) | 25–32 GB/s | — | — |

## Zgodność

- `./python -m test test_json` → 260 testów, `SUCCESS` (baza: 252; doszły cztery nowe
  testy w dwóch klasach).
- `scripts/verify-scanstring.py` → **153 728** porównań `json.decoder.scanstring`
  z `json.decoder.py_scanstring`, 0 różnic; zrzut wyników bajt w bajt identyczny dla
  kompilacji bazowej, z wersją 1 i z wersją 2. Porównywane są wartości oraz typ
  i pozycja błędu — sam tekst komunikatu C różni się od wersji w Pythonie także
  w kompilacji bazowej.
- Zakres: długości 0–40, 63–65, 127, 128, 255, 256, 1023; znaki 1-, 2- i 4-bajtowe;
  cudzysłów, ukośnik, `\u00e9`, pary zastępcze, niepoprawna ucieczka, znaki kontrolne
  w trybie `strict` i poza nim, klucze i wartości, napisy niedomknięte.
- Testy w łatce (`Lib/test/test_json/test_scanstring.py`) obejmują granice bloków,
  napisy niedomknięte, znak kontrolny za blokiem, długie klucze i fragmenty po
  pierwszej ucieczce.

## Czego jeszcze nie ma

1. **Pomiar w konfiguracji wydaniowej jest zrobiony na x86-64** (poniżej), ale
   brakuje Clanga i Windows. Wersja 2 wygrała w obu przebiegach: bez PGO, gdzie baza
   jest już wektoryzowana 32-bajtowo, i z PGO+LTO, gdzie baza traci wektoryzację.

### CI, `pgo=0`: baza wektoryzowana, wersja 2 nadal szybsza

[`51704480481`](../results/actions/51704480481/), GCC 15.2.0, Intel Xeon 6973P-C,
12 rund, 30 160 zgodnych wartości lub pozycji błędu. `vec-main.txt` pokazuje pętlę
bazową z wektorami 32-bajtowymi, `vec-json-v2.txt` — bloki wersji 2.

| Benchmark | zmiana | IQR | wygrane |
| --- | ---: | ---: | ---: |
| `json_ascii_text` | **+42,93%** | 0,51 pp | **12/12** |
| `json_mixed_lengths` | **+44,66%** | 0,68 pp | **12/12** |
| `json_latin1_text` | **+41,61%** | 0,77 pp | **12/12** |
| `json_escaped_text` | **+17,15%** | 0,77 pp | **12/12** |
| `json_short_fields` | **+6,47%** | 2,09 pp | **12/12** |
| `json_numbers` / `json_wide_text` / `json_small` / start | −0,4% … +0,1% | — | 3–7/12 |
| `json_twitter` | −1,01% | 3,09 pp | 4/12 |

Tydzień temu ten sam wariant w wersji 1 przegrywał tam 34–45% na długich napisach.
Różnica bierze się z `ctz`: wersja 1 po trafionym słowie wracała do pętli skalarnej,
wersja 2 wskazuje bajt od razu.

### CI, `pgo=1` (PGO i LTO): wersja 2 poprawia wersję 1

[`51704492249`](../results/actions/51704492249/), GCC 15.2.0, AMD EPYC 9V74, 12 rund,
30 160 zgodnych przypadków, ten sam proces (`paired`) w nawiasie.

| Benchmark | zmiana | IQR | wygrane |
| --- | ---: | ---: | ---: |
| `json_ascii_text` | **+89,95%** (+90,19%) | 0,32 pp | **12/12** |
| `json_latin1_text` | **+90,06%** (+90,32%) | 0,11 pp | **12/12** |
| `json_mixed_lengths` | **+81,29%** (+80,84%) | 0,32 pp | **12/12** |
| `json_wide_text` | +17,36% (+17,55%) | 0,52 pp | **12/12** |
| `json_escaped_text` | +8,46% (+8,71%) | 2,78 pp | **12/12** |
| `json_twitter` | **+6,35%** (+5,52%) | 1,45 pp | **12/12** |
| `json_small` / `json_short_fields` | +2,6% / +1,9% | — | 9–11/12 |
| `json_numbers` | −0,25% (**−3,51%** w `paired`) | 1,21 pp | 6/12 (**0/12**) |

Wersja 3 (wersja 2 + NEON) odtworzyła te wyniki na x86-64 w osobnym przebiegu
([`51707554560`](../results/actions/51707554560/)): +43,10%, +44,43%, +41,77%,
+16,95% i +6,42%, wszystkie 12/12, 30 160 zgodnych przypadków.

Wersja 1 w tej konfiguracji dawała +76,56% na długim ASCII i +2,06% na Twitterze;
wersja 2 daje +89,95% i +6,35%, a przy tym nie przegrywa niczego bez PGO.
Do rozstrzygnięcia przed PR zostaje `json_numbers` w trybie `paired` (−3,51%, 0/12)
— korpus bez napisów, więc to układ kodu, nie skaner; w `bench` ten sam korpus dał
−0,25%. Możliwe wyjścia: powtórzyć na drugim runnerze albo przenieść funkcję
pomocniczą do osobnej jednostki kompilacji.

2. **ARM64.** Ścieżka NEON jest w wersji 3 łatki i została skrośnie skompilowana
   (`--target=aarch64-linux-gnu`, clang z pakietu zig: `cmeq`, `umaxv`, `fmov` w kodzie
   funkcji), a jej algorytm lokalizacji bajtu jest fuzzowany na dowolnej maszynie jako
   wariant `v7_neonsim` w `deliverables/scanstring_bench.c`. **Nie została uruchomiona
   na sprzęcie ARM64.** Od tego jest
   [`.github/workflows/arm64.yml`](../.github/workflows/arm64.yml): buduje `main`,
   `json-v2` (SWAR) i `json-v3` (NEON) na `macos-14`, porównuje 153 728 wyników
   i mierzy trzy warianty na jednej maszynie. Uwaga: `workflow_dispatch` wymaga pliku
   workflow na gałęzi domyślnej, więc uruchomienie jest możliwe po scaleniu do `main`.
3. **Windows.** `_M_X64` jest w guardzie, ale kompilacja MSVC i test
   `test_json` na Windows pozostają do wykonania.
4. **AVX2.** Nie w łatce. Szerokość 32 B daje jeszcze ~1,5–1,8× na samym skanerze,
   ale wymaga `-mavx2` albo `target_clones`, więc jest osobną decyzją.
5. **Wpis `Misc/NEWS.d`** i podpisane CLA (PSF) są wymagane, żeby cokolwiek przyjął
   upstream. Łatka celowo ich nie zawiera, dopóki nie ma pomiaru z punktu 1.

## Odtworzenie

```bash
# sam skaner, bez budowania CPythona
cc -O3 -o /tmp/scanstring_bench deliverables/scanstring_bench.c
/tmp/scanstring_bench

# kompilacja skrośna ścieżki AArch64 bez sprzętu ARM (clang z pakietu zig)
python3 -m venv zenv && zenv/bin/pip install ziglang
cat > /tmp/neon_check.c <<'EOF'
#include <arm_neon.h>
#include <stdint.h>
int main(void) {
    uint8x16_t a = vdupq_n_u8('"');
    uint8x16_t b = vld1q_u8((const unsigned char *)&a);
    return vmaxvq_u8(vceqq_u8(a, b));
}
EOF
zenv/bin/python-zig cc --target=aarch64-linux-gnu -O3 -S -o - /tmp/neon_check.c | grep -E 'cmeq|umaxv'

# seria końcowa na gotowych kompilacjach, korpusy generowane lokalnie
python3 scripts/make-local-corpora.py work/corpora
taskset -c 1 python3 scripts/bench-loads.py work/corpora 9 \
    base=work/build/main/python v2=work/build/json-v2/python

# kompilacja CPythona i porównanie
bash scripts/build-cpython.sh            # BUILD_VARIANTS="main json-v2"
./work/build/json-v2/python -m test test_json
./work/build/json-v2/python scripts/verify-scanstring.py --dump work/results/v2.dump

# seria końcowa (Rust + Rayon), jak w REPRODUKCJA.md
lab=target/release/cpython-json-lab
"$lab" bench  "$twitter" work/results/cpython-v2.json work/build/main/python work/build/json-v2/python
"$lab" paired "$twitter" work/results/paired-v2.json  work/build/main/python \
        work/build/main/Modules/_json.*.so work/build/json-v2/Modules/_json.*.so
```
