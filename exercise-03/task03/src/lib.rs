//! # Aufgabe 03
//!
//! ## Thema
//! - Primzahlen
//! - Contracts und Assertions
//! - Testing
//!
//! ## Ziel
//! - Der Code kompiliert und alle Test laufen durch
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//!
//! ## Hinweise
//! Implementieren Sie zuerst den Algorithmus zur Prüfung auf eine Primzahl.
//! Es ist ausreichend, wenn Ihre Implementierung nur positive Zahlen behandelt.
//! Folgende Definitionen gelten für Primzahlen:
//! - Natürliche Zahl n mit exakt zwei Teilern (1 und n)
//!   - ℙ = { n ∈ ℕ | d(n) = 2 }
//!
//! Nutzen Sie dazu eine bedingte Schleife.
//! Für die weitere Vorbedingung implementieren Sie einen entsprechenden Contract.
//!
//! ### Tipp
//! Wenn Sie mit negativen Zahlen arbeiten wollen, können Sie die Betragsmethode `abs()` nutzen, welche
//! für alle nummerischen primitiven Datentypen implementiert ist.
//! ```ignore
//! let a = 10;
//! let b = -10;
//! println!("{}, {}", a.abs(), b.abs()); // Prints "10, 10"
//! ```

pub fn is_prime(n: i32) -> bool {
    todo!("Add contract");
    let mut i = todo!("Add start value");
    todo!("Implement conditional loop for prime check");

    true // Default return value if "n" is a prime number
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checking_is_prime() {
        let data = [
            (2, true),
            (3, true),
            (4, false),
            (5, true),
            (6, false),
            (7, true),
            (8, false),
            (9, false),
            (10, false),
            (11, true),
            (12, false),
            (13, true),
            (14, false),
            (15, false),
            (16, false),
            (17, true),
            (18, false),
            (19, true),
            (20, false),
        ];
        for (n, b) in data {
            assert_eq!(is_prime(n), b);
        }
    }

    #[test]
    #[should_panic]
    fn checking_is_prime_precondition() {
        assert!(is_prime(1));
    }
}
