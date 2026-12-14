//! # Aufgabe 03
//!
//! ## Ziel
//! -  Alle Tests werden bestanden (gern eigene hinzufügen)
//!
//! ## Themen
//! - Lösen einer Aufgabe über den Ansatz der Rekursion
//! - Implementieren des ersten Algorithmus: Fibonacci-Folge
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//! Eine Rekursion, im Vergleich zur Iteration, ruft sich mit aktualisierten Daten immer wieder selbst auf,
//! bis ein definierter Zielzustand erreicht ist.
//!
//! Lesen Sie sich als Einstieg folgende Dokumentation durch:
//! -> https://www.geeksforgeeks.org/dsa/introduction-to-recursion-2/
//!
//! Für die Fibonacci-Folge können Sie die Wikipedia nutzen:
//! -> https://de.wikipedia.org/wiki/Fibonacci-Folge
//!
//! Sonstige Hinweise (analog zu E01-T08):
//! - Startwerte bei uns sind 0,1.
//! - Versuchen Sie, die maximal abspeicherbare Größe des genutzten Datentyps nicht zu überschreiten (`u32`)
//! - Implementieren Sie danach den rekursiven Ansatz (siehe Doku dazu)

// Calculate fibonacci using recursive approach
fn fibonacci_recursive(number: u32, previous: u32, current: u32) -> u32 {
    // Das `todo!()` ist ein Platzhalter und muss durch Ihre Implementation ersetzt werden
    todo!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fibonacci_recursive() {
        assert_eq!(fibonacci_recursive(10, 0, 1), 89);
    }
}
