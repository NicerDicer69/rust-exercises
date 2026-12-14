//! # Aufgabe 4
//!
//! ## Ziel
//! - Alle Tests werden bestanden
//!
//! ## Themen
//! - Shadowing
//! - Assertions (notgedrungen)
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//! ### Shadowing
//! In Rust können Variablen prinzipiell mehrfach deklariert werden:
//! ```ignore
//! let a = 5;
//! println!("{}",a);
//! let mut a = 7.4
//! ```
//! Dabei kann auch der Typ verändert werden.
//! Auf die alte Variable kann ab der Neudeklaration nicht mehr zugegriffen werden.
//! Man sagt, die alte Variable wurde "shadowed".
//!
//! ### Assertions
//! In Rust kann man Kriterien zur Laufzeit überprüfen lassen und eine Panic auslösen lassen, wenn
//! sie nicht erfüllt sind.
//! Man spricht von "Assertions".
//! Assertions werden in Rust wie `println!` realisiert.
//! Eine einfache Assertion ist `assert_eq!`.
//! Sie nimmt zwei Werte und erzeugt eine Panic, wenn diese nicht gleich sind.
//! ```ignore
//! // Erzeugt immer eine Panic
//! assert_eq!(3,4);
//! // Erzeugt eine Panic, wenn a und b nicht gleich sind
//! assert_eq!(a,b);
//! ```

// Die nächsten drei Zeilen Code bitte ignorieren, er ist nur da, damit es etwas zum Testen gibt.
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
        // TODO
        assert_eq!(result, 6);
        // TODO
        assert_eq!(result, true);
        // TODO
        result = result + 4;
        assert_eq!(result, 7);
    }
}
