# Lokalna kontrola GCC 14.2 z pełnym treningiem

Powtórzono kontrolę krótkiego treningu na lokalnym GCC 14.2.0, Intel Xeon Platinum 8573C i logicznym CPU 0. Tym razem każdy moduł miał pełny standardowy trening PGO z ziarnem 42, bez LTO i 12 rund pomiarowych. [Wcześniejszy krótki trening](../../51683346085/)

| Korpus | SWAR | Split-scalar |
| --- | ---: | ---: |
| Twitter | +7,29% | **+18,11%** |
| CITM | +0,30% | +3,54% |
| Długie ASCII | **+80,83%** | +45,67% |
| Długie Latin-1 | **+81,49%** | +44,89% |
| Dwubajtowy Unicode | +44,61% | **+68,81%** |
| Czterobajtowy Unicode | +40,78% | **+59,59%** |
| Mieszane długości | **+54,63%** | +32,32% |
| Sekwencje ucieczki | −2,51% | −3,45% |
| Krótkie pola | −2,90% | +0,84% |
| Liczby | +0,70% | +1,57% |

Tabela podaje medianę skrócenia czasu `json.loads()` względem bazy. Przy pełnym treningu split-scalar wygrał 12/12 rund dla długiego ASCII i dla dokumentu Twittera. Dla sekwencji ucieczki wygrał 2/12 w obu trybach pomiarowych, ze stratą mediany około 3,3–3,5%. Dalszy pomiar tego przypadku jest potrzebny przed rekomendacją łatki. Zysk CITM po zmianie modułu na split-scalar wyniósł 3,54% przy IQR 3,97 pp. Wspólne wyniki z GCC 14.3 i 15.2 wskazują, że warto dalej testować split-scalar na rzeczywistych dokumentach, a SWAR zachowuje przewagę na długich napisach jednobajtowych. [GCC 14.3 na Actions](../gcc14-module/) · [GCC 15.2 bez LTO](../../51683346085/)

[Próbki json.loads](bench.json) · [Próbki split-scalar w jednym procesie](paired-split.json) · [Próbki SWAR w jednym procesie](paired-swar.json) · [Testy](validation.txt) · [Metadane](environment.txt)
