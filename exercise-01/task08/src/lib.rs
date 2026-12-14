//! # Aufgabe 8
//!
//! ## Ziel
//! - Alle Tests werden bestanden (gern eigene hinzufügen)
//!
//! ## Themen
//! - Lösen einer Aufgabe über den Ansatz der Iteration
//! - Implementieren des ersten Algorithmus: Fibonacci-Folge
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//! Eine Iteration nutzt Schleifen zum Durchgehen aller Optionen oder Daten.
//!
//! Zum Einstieg für die Fibonacci-Folge können Sie die Wikipedia nutzen:
//! -> https://de.wikipedia.org/wiki/Fibonacci-Folge
//!
//! Sonstige Hinweise:
//! - Startwerte bei uns sind 0,1.
//! - Versuchen Sie, die maximal abspeicherbare Größe des genutzten Datentyps nicht zu überschreiten (`u32`)
//! - Implementieren Sie zuerst den iterativen Ansatz mithilfe einer Schleife

// Calculate fibonacci using iterative approach
fn fibonacci(number: u32) -> u32 {
    let mut a = 0;
    let mut b = 1;

    // Das `todo!()` ist ein Platzhalter und muss durch Ihre Implementation ersetzt werden
    todo!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(10), 89);
    }
}

