# Praca domowa II — Interpreter

*3 grudnia 2026*

## 1. Instrukcja

Zaprojektuj prosty język programowania i napisz jego interpreter. Składnia języka i jego dokładne działanie nie są szczegółowo wyspecyfikowane. Wymagane są tylko wszystkie elementy wymienione w sekcji 2, ale szczegóły pozostawione są własnym decyzjom. Możliwe jest też dodanie dowolnych innych funkcjonalności.

Termin projektu: 14.01.2027. Każdy tydzień opóźnienia skutkuje obniżeniem maksymalnej liczby punktów o 5.

W sekcji 2 znajdziesz wymaganą do zaimplementowania funkcjonalność. Za jej pełną implementację otrzymać możesz 20pkt. W sekcji 3 znajdziesz dodatkową funkcjonalność. Przy każdej funkcjonalności znajduje się liczba dodatkowych punktów za jej implementację i jej identyfikator. Aby otrzymać punkty za dodatkową funkcjonalność, musisz zaimplementować funkcjonalność z sekcji 2 za przynajmniej 15 punktów. W sekcji 4 znajdziesz rzeczy, których nie możesz robić w projekcie.

Całkowicie zabronione jest używanie bibliotek innych niż te, które dozwolone są w poleceniu. Projekty używające innych bibliotek nie będą sprawdzane. Dozwolone biblioteki to:

- `pest`, `chumsky`, `nom`,
- `thiserror`, `anyhow`, `ariadne`,
- `clap`,
- `rustyline`.

Dozwolone jest używanie dowolnych elementów z biblioteki standardowej, o ile nie są one zakazane przez sekcję 4.

Ocena za projekt liczona jest ze wzoru

$$k = \min(r + a + p, 40),$$

gdzie $k$ — ocena końcowa, $r$ — punkty z sekcji 2, $a = 0$ jeśli $r < 15$, lub $a$ jest równe punkty z sekcji 3 jeśli $r \ge 15$, $p$ — punkty z sekcji 4.

---

## 2. Wymagana funkcjonalność

1. **(3pkt)** Parsowanie programu przy pomocy biblioteki `pest`, `chumsky` lub `nom` do drzewa składniowego (AST). Można też napisać własny parser (patrz `hand_parser`), ale to raczej dla osób, które już miały Metody Translacji.
2. **(1pkt)** Uruchamianie programu z pliku podanego jako argument interpretera. Wypisywanie wartości na standardowe wyjście.
3. **(2pkt)** Wartości i operatory.
   - **(a)** Liczby całkowite, wartości logiczne, napisy i tablice.
   - **(b)** Operatory arytmetyczne, porównania i logiczne z poprawną kolejnością wykonywania działań.
4. **(1pkt)** Instrukcja `if` (z gałęzią `else`) i pętla `while`.
5. **(2pkt)** Definiowanie i wywoływanie funkcji z argumentami, zwracanie wartości.
6. **(1pkt)** Zmienne lokalne i globalne: deklarowanie, odczyt i przypisywanie.
7. **(2pkt)** Tablice i napisy.
   - **(a)** Tworzenie tablic, odczyt i zapis ich elementów. Dostęp do długości tablicy.
   - **(b)** Ciągi znakowe. Dostęp do pojedynczych znaków napisu i jego długości.
8. **(3pkt)** Wątki. Uruchomienie funkcji w nowym wątku. Oczekiwanie na zakończenie wątku (`join`), które zwraca wartość zwróconą przez funkcję wątku. Wątki współdzielą zmienne globalne.
9. **(2pkt)** Muteksy (zwykłe, jak w C, a nie przechowujące dane, jak w Ruście).
10. **(1pkt)** Błędy (np. składniowe, dzielenie przez zero, niezdefiniowana zmienna) zgłaszane są z numerem linii, w której wystąpiły, i nie są obsługiwane przez `panic` na poziomie Rusta.
11. **(2pkt)** W katalogu `examples` zaimplementowane przy pomocy języka następujące programy:
    - **(a)** obliczanie liczb Fibonacciego,
    - **(b)** sprawdzanie, czy napis jest palindromem,
    - **(c)** quicksort używający wielu wątków.
12. **Plik `README.md`, który zawiera:**
    - **(a)** Opis składni i działania języka z przykładami.
    - **(b)** Opis struktury projektu.
13. **Plik `ADDITIONS`** zawierający listę zaimplementowanych funkcjonalności z sekcji 3 w postaci listy ich identyfikatorów, np. plik ten może wyglądać tak:
    ```text
    for_loops
    structs
    methods
    ```

---

## 3. Dodatkowa funkcjonalność

Każdą zaimplementowaną dodatkową funkcjonalność zademonstruj programem w katalogu `examples`.

### Parsowanie i uruchamianie

1. **(5pkt, `hand_parser`)** Własny lekser i parser zamiast biblioteki do parsowania. Biblioteki `pest`, `chumsky` i `nom` nie mogą występować w `Cargo.toml`. Błędy składniowe zgłaszane są z numerem linii i kolumny.
2. **(1pkt, `args`)** Argumenty wiersza poleceń podane po ścieżce do programu są dostępne w programie.
3. **(1pkt, `stdin`)** Wczytywanie danych ze standardowego wejścia.
4. **(1pkt, `file_io`)** Odczyt i zapis plików.
5. **(2pkt, `repl`)** Uruchomienie interpretera bez pliku otwiera REPL, który zachowuje stan (zmienne, funkcje) między kolejnymi wprowadzonymi fragmentami kodu i po zgłoszeniu błędu kontynuuje działanie.
6. **(2pkt, `caret_errors`)** Komunikaty błędów pokazują linię kodu, w której wystąpił błąd, ze znakiem `^` pod kolumną, w której wystąpił.

### Elementy języka

7. **(2pkt, `formatting`)** Formatowanie napisów w czasie działania programu, np. interpolacja i/lub funkcja formatująca.
8. **(2pkt, `for_loops`)** Pętla `for` oraz instrukcje `break` i `continue` działające we wszystkich pętlach.
9. **(3pkt, `exceptions`)** Wyjątki: rzucanie dowolnej wartości i jej łapanie. Niezłapany wyjątek przerywa program.
10. **(3pkt, `modules`)** Importowanie innego pliku źródłowego, aby móc użyć zdefiniowanych w nim rzeczy.
11. **(3pkt, `first_class_functions`)** Funkcje jako wartości: przypisywanie do zmiennych, przekazywanie jako argumenty i zwracanie. Funkcje anonimowe, które nie przechwytują zmiennych lokalnych.
12. **(5pkt, `enums`)** Typy wyliczeniowe na wzór enumów z Rusta (warianty mogą przechowywać dane) oraz instrukcja `match` ze wzorcami wiążącymi dane wariantów.
13. **(2pkt, `dicts`)** Słowniki: tworzenie, odczyt, zapis i usuwanie wartości pod kluczem, sprawdzenie, czy klucz istnieje.
14. **(3pkt, `references`)** Referencje do wartości dowolnego typu. Bez rozróżnienia na referencje mutowalne i niemutowalne.
15. **(3pkt, `structs`)** Struktury: definiowanie, tworzenie, odczyt i przypisywanie pól.
16. **(2pkt, `methods`, wymaga `structs`)** Metody struktur z dostępem do obiektu, na którym zostały wywołane.
17. **(3pkt, `inheritance`, wymaga `methods`)** Dziedziczenie: struktura może rozszerzać inną, dziedzicząc jej pola i metody oraz nadpisując metody.

### Typy

18. **(8pkt, `types`)** Jawne typy w języku i sprawdzanie poprawności typów całego programu przed jego uruchomieniem. Zmienne, argumenty funkcji i zwracana wartość muszą mieć jawnie podany typ. Błędy typów zgłaszane są z numerem linii. Jeśli zaimplementowane jest również `structs`, to wymagane są typy w polach struktur (+1pkt). Jeśli `enums`, to też w enumach (+1pkt).
19. **(3pkt, `generic_functions`, wymaga `types`)** Funkcje generyczne, tj. funkcje mogą przyjmować dodatkowo dowolną liczbę parametrów typów i używać ich w typach argumentów oraz zwracanej wartości.
20. **(5pkt, `generic_types`, wymaga `types`, `structs`)** Generyczne struktury, tj. struktury mogą mieć parametry typów, używane jako typy ich pól.

### Współbieżność

21. **(2pkt, `channels`)** Kanały do przesyłania wartości między wątkami. Analogiczne do `std::sync::mpsc`.
22. **(3pkt, `deadlock_detection`)** Wykrywanie deadlocków w czasie działania programu: gdy wątki czekają na swoje muteksy w cyklu, program zgłasza błąd wykonania zamiast się zawiesić.

### Implementacja

23. **(3pkt, `tail_calls`)** Optymalizacja wywołań ogonowych (https://en.wikipedia.org/wiki/Tail_call): wywołanie funkcji w pozycji ogonowej nie powiększa stosu interpretera.
24. **(3pkt, `optimisations`)** Optymalizacje drzewa składniowego przed uruchomieniem: zwijanie stałych (https://en.wikipedia.org/wiki/Constant_folding) i usuwanie martwego kodu. Optymalizacje nie zmieniają zachowania programu, w tym zgłaszanych błędów.
25. **(10pkt, `bytecode`)** Kompilacja programu do kodu bajtowego i wykonywanie go na maszynie wirtualnej. Wszystkie elementy języka, w tym wątki i muteksy, działają na maszynie wirtualnej.
26. **(5pkt, `debugger`)** Debugger: ustawianie punktów przerwania, wykonywanie programu krok po kroku, podgląd stosu wywołań i wartości zmiennych. Debugger może ignorować wątki.

### Inne

27. **(1-3pkt, `custom`)** Dowolna inna dodatkowa funkcjonalność, oceniana subiektywnie przez prowadzącego (najlepiej skonsultować przed terminem oddania).

---

## 4. Praktyki zakazane

Pojawienie się któregokolwiek z poniższych elementów w projekcie skutkuje odjęciem tylu punktów, ile sprecyzowano.

1. Użycie metod `unwrap`, `expect` lub makra `panic`. `-1pkt` za 1 lub 2 użycia, `-2pkt` za więcej użyć. Dozwolone jednak używanie w testach. Dozwolone jest też użycie `unwrap` i `expect` tam, gdzie błąd w dowodliwy sposób nie może wystąpić, np. przy pobieraniu dzieci węzła drzewa zwróconego przez `pest`, których istnienie gwarantuje gramatyka:
   ```rust
   // let_stmt = { "let" ~ ident ~ "=" ~ expr ~ ";" }
   let mut inner = pair.into_inner();
   let name = inner.next().unwrap(); // ident jest zawsze obecny
   let value = inner.next().unwrap(); // expr jest zawsze obecny
   ```
2. Używanie struktury, gdzie właściwy byłby `enum`, to jest trzymanie w strukturze pól, których wartość czasami ma, a czasami nie ma znaczenia, np.
   ```rust
   struct IP {
       v4: String,
       v6: String,
       is_v4: bool
   }
   ```
   `-1pkt` za jedno wystąpienie, `-2pkt` za więcej.
3. Ignorowanie błędów, kiedy powinny być obsłużone, np. wołanie funkcji, która zwraca `Result<T, E>` i sprawdzanie przez `if let` tylko przypadku `Ok`, kiedy błąd ma znaczenie (jeśli nie ma, to oczywiście dozwolone). `-1pkt` za jedno lub 2 wystąpienia, `-2pkt` za więcej.
4. Funkcje dłuższe niż 40 linijek. `-1pkt` za 1 lub 2, `-2pkt` za więcej.
5. Funkcje, które niepotrzebnie przejmują własność obiektów, kiedy mogłyby je tylko pożyczać. `-1pkt` za 1-3 takich funkcji. `-2pkt` za więcej.
6. Używanie `clone`, kiedy jest niepotrzebny (tzn. kod kompiluje się po jego usunięciu, a nie wpływa to na logikę). `-1pkt` za jedno lub więcej użyć.
7. Używanie `unsafe`, `-2pkt`.
