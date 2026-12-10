# Automaty komórkowe (Praca domowa nr. 1)

## Struktura projektu

Projekt podzielony jest na trzy katalogi (`docs/`, `patterns/`, `src/`) oraz pliki konfiguracyjne i dokumentację w katalogu głównym (`Cargo.toml`, `ADDITIONS`, `README.md`):

- `docs/` - treść zadania (`lab_6.pdf`) oraz jej wersja tekstowa w Markdown.
- `patterns/` - pliki tekstowe z przykładowymi wzorcami startowymi dla Gry w życie, Brian's Brain oraz Mrówki Langtona (wzięte ze strony udostępnionej przez prowadzącego: https://pages.mini.pw.edu.pl/~zygulas/rust/labs/6/2026Z/patterns/).
- `src/` - kod źródłowy podzielony na część biblioteczną (`lib.rs`) i na aplikację (`main.rs`):
  - `lib.rs` - deklaruje moduły biblioteki (`cell`, `error`, `grid`, `pattern`, `rules`, `simulation`).
  - `cell.rs` - podstawowe cechy `Cell` i `Rule<C: Cell>` oraz enum `Neighbourhood` (`Moore`, `VonNeumann`) w konwencji `(row, col)` w kolejności zgodnej z ruchem wskazówek zegara.
  - `error.rs` - wspólny enum `Error` (oparty o `thiserror`) i alias `Result<T>`.
  - `grid.rs` - generyczna siatka `Grid<C: Cell>`, tryb krawędzi `EdgeMode` (`Dead`, `Wrap`), synchroniczny krok `step`, `Display` oraz kolorowe wypisywanie `display_colored`.
  - `simulation.rs` - generyczna struktura `Simulation<C, R>` łącząca siatkę, regułę i licznik pokoleń.
  - `pattern.rs` - parsowanie wzorców z tekstu/pliku oraz wklejanie (`paste`, `paste_centered`).
  - `rules/` - konkretne automaty i ich typy komórek:
    - `mod.rs` - eksport podmodułów reguł.
    - `life.rs` - `LifeCell`, `GameOfLife` oraz `LifeLike` (reguły `B/S`).
    - `briain.rs` - `BriainCell` i reguła `Briain` (chodzi o Brian's Brain, jest tu pewna gra słów xD).
    - `langtons_ant.rs` - `Color`, `Direction`, `AntCell` i reguła `LangtonsAnt`.
  - `cli.rs` - moduł binarny (deklarowany w `main.rs`), definicja argumentów wiersza poleceń przez `clap`.
  - `main.rs` - punkt wejścia aplikacji, korzysta z biblioteki `home_task_1`, zawiera wyłącznie parsowanie argumentów, główną pętlę symulacji, wypisywanie do terminala i zwracanie kodu wyjścia.

Zależności w bibliotece wyglądają następująco: `error` -> `cell` -> `grid` -> `pattern` / `simulation` -> `rules`, a `main.rs` jedynie spina je w aplikację CLI.

## Funkcjonalności spoza polecenia i szczegóły implementacji

- **Symbole Mrówki Langtona na czarnej komórce**: `N`, `E`, `S`, `W` (odpowiednio mrówka zwrócona w górę, w prawo, w dół i w lewo na czarnej klatce).
- **Losowa inicjalizacja bez pliku wzorca**:
  - Gra w życie / `LifeLike`: 25% żywych komórek, 75% martwych.
  - Brian's Brain: 25% `On`, 10% `Dying`, 65% `Off`.
  - Mrówka Langtona: losowe czarno-białe pola (50/50) oraz jedna mrówka umieszczona na środku siatki w losowym kierunku.
- **Konwencja współrzędnych i kolejność sąsiadów**: siatka używa indeksowania `(row, col)`, a sąsiedzi w obu sąsiedztwach przekazywani są zgodnie z ruchem wskazówek zegara (`Moore`: `[NW, N, NE, E, SE, S, SW, W]`, `VonNeumann`: `[N, E, S, W]`).
- **Funkcjonalności dodatkowe z sekcji 3** (wymienione w pliku `ADDITIONS`):
  - `colour` – metoda `Cell::ansi_color` zwraca kody kolorów ANSI z poziomu biblioteki (`Grid::display_colored`), dzięki czemu każdy stan komórki ma własny kolor w terminalu (mrówka ma stały czerwony kolor niezależnie od koloru pola pod nią).
  - `rule_strings` – reguła `LifeLike` parsowana z notacji `B<0-8>/S<0-8>` (np. `--rule B36/S23`, `--rule B2/S`), niepoprawne napisy zgłaszają `Error::InvalidRuleString`.
- **Uruchamianie**:
  - `--rule` przyjmuje `life`, `brain` (lub `briain`), `ant` albo regułę `B.../S...`.
  - Flaga `-H` / `--height` ustawia wysokość siatki (`-h` zostawione dla `--help`).

## Ulubiony moduł

Moim ulubionym modułem był `cell.rs`. Zdefiniowanie w nim powiązanych ze sobą traitów `Cell` i `Rule<C: Cell>` oraz enuma `Neighbourhood` dało moim zdaniem niesamowicie wysoki poziom abstrakcji w całym projekcie. Dzięki temu cała logika siatki (`Grid`), symulacji (`Simulation`) i wczytywania wzorców (`pattern`) została napisana raz i potem można było łatwo rozwijać program o kolejne funkcjonalności w naprawdę prosty sposób. Najlepiej było to widać przy dodawaniu nowych automatów oraz funkcjonalności dodatkowych - wystarczyło dopisać nową implementację traita bez przebudowywania reszty programu.
