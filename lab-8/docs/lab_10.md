# Programowanie obiektowe i równoległe

*10 grudnia 2026*

## Instrukcja

Zadanie zaimplementuj jako bibliotekę. Kod startowy dołącz do projektu jako `lib.rs`. Dopuszczalne jest użycie tylko biblioteki standardowej.

1. Pobierz plik z kodem startowym.
2. Zaimplementuj wszystkie elementy z sekcji *Funkcjonalność*.
3. Napraw wszystkie ostrzeżenia kompilatora.
4. Sprawdź, czy program przechodzi testy (`cargo test`).
5. Użyj `cargo clippy`, aby znaleźć typowe problemy i je poprawić.

## Funkcjonalność

1. **(Polimorfizm przez cechy)** Zaimplementuj funkcje sumujące pola figur:
   - `total_area_generic<T: Shape>(items: &[T]) -> f64` — zwraca sumę `area()` wszystkich elementów przez statyczną dyspozycję.
   - `total_area_dyn` przyjmuje wycinek `Box`-ów z dowolnymi typami implementującymi `Shape` i zwraca sumę ich pól przez dynamiczną dyspozycję. Uzupełnij brakujący argument w sygnaturze.

2. **(Kompatybilność cech z `dyn`)** Cecha `Transform` nie jest *dyn compatible* (dawniej *object safe*). Wyjaśnij dlaczego i popraw jej definicję tak, by była (np. rezygnując z ogólności metody `apply`). Następnie:
   - Zaimplementuj `Transform` dla `Add` (dodaje `k` do argumentu, `name()` zwraca `"add"`) i `Mul` (mnoży argument przez `k`, `name()` zwraca `"mul"`).
   - Zaimplementuj `apply_all_dyn(seq: &mut [f64], t: &dyn Transform)` — zastosuj transformację `t` do wszystkich elementów `seq` w miejscu.

3. **(Downcasting z `Any`)** Zaimplementuj `sum_all_i32(boxes: &[Box<dyn Any>]) -> i32` — zwróć sumę tylko tych wartości, które są typu `i32` (inne zignoruj).

4. **(Wątki — spawn/join)** `spawn_sum(v: Vec<i32>)` — uruchom wątek liczący sumę elementów `v` (użyj `std::thread::spawn`), a następnie wypisz wynik w wątku wywołującym po `join` (nie w wątku potomnym).

5. **(Wątki — `thread::scope`)** `sum_scoped(parts: &[&[i32]]) -> i32` — uruchom przy pomocy `std::thread::scope` osobny wątek dla każdego elementu `parts`. Każdy wątek sumuje swoją część i zwraca sumę częściową; wątek główny sumuje sumy częściowe i zwraca całość.

6. **(Zatrucie `Mutex`)** `parallel_increment(n_threads, iters) -> i64` — utwórz licznik o wartości `0` w `Arc<Mutex<i64>>` i uruchom `n_threads` wątków. Każdy wątek wykonuje `iters` iteracji, w każdej blokuje muteks i zwiększa licznik o `1`. Wątki o indeksach parzystych panikują w ostatniej iteracji, przed zwiększeniem licznika, co powoduje zatrucie muteksu. Obsłuż zatruty muteks przy jego blokowaniu (`lock` zwraca wtedy błąd). Wykonaj `join` na wszystkich wątkach i na podstawie jego wyniku wypisz indeksy wątków, które spanikowały. Zwróć końcową wartość licznika.

7. **(Kanały `mpsc`)** `pipeline(n, threads) -> i32` — utwórz kanał i `threads` wątków-producentów, z których każdy wysyła do kanału kolejno liczby $1, 2, \dots, n$. Oddzielny wątek agregujący (nie wątek główny) sumuje wszystkie wartości z kanału. Funkcja zwraca sumę policzoną w tym wątku.

## Wymagania

- Kod kompiluje się ze stabilnym kompilatorem Rust.
- Brak ostrzeżeń kompilatora i `clippy` (w tym o nieużywanych elementach).
- Wszystkie testy przechodzą.

## Ocena (3 pkt)

- **1 pkt:** Praca w trakcie laboratorium.
- **1 pkt:** Pełna funkcjonalność (implementacja zgodna z wymaganiami).
- **1 pkt:** Prezentacja rozwiązania i odpowiedzi na pytania prowadzącego.
