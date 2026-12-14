//! # Aufgabe 5
//!
//! ## Ziel
//! - Alle Tests werden bestanden
//!
//! ## Themen
//! - Anweisungen/Ausdrücke
//! - Blöcke (nur Rückgabewerte)
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//! ### Anweisungen/Ausdrücke
//! In Rust werden Anweisungen mit einem Semikolon abgeschlossen.
//! Es ist prinzipiell möglich, mehrere Anweisungen auf eine Zeile zu schreiben (mit Semikolon
//! getrennt), das gilt jedoch allgemein als *sehr* schlechter Stil.
//!
//! ### Rückgabewerte von Blöcken
//! Geschweifte Klammern öffnen und schließen in Rust einen "Block". Ein solcher Block ist zum
//! Beispiel die Main-Funktion.
//! ```ignore
//! fn main () {
//!  //...
//! }
//! ```
//! Steht vor der schließenden Klammer ein Ausdruck (ohne Semikolon), so ist dieser Ausdruck der
//! Rückgabewert des Blockes:
//! ```ignore
//! let a = { 5 } // a ist 5
//! let b = { let c = 3; c + a } // b ist 8
//! ```
//! Steht vor der schließenden Klammer jedoch eine Anweisung (mit Semikolon), so gibt der Block den
//! "Unit Type" `()` zurück.
//! Es ist gleichzeitig ein Typ als auch ein Wert, der Typ kann nur diesen Wert annehmen.
//! Man kann ihn als Typ verwenden, wie die anderen Typen auch.

// Die nächsten drei Zeilen Code bitte ignorieren, er ist nur da, damit es etwas zum Testen gibt.
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let test = {
            4;
        }; //TODO
        assert_eq!(test, 4);
    }

    #[test]
    fn it_works_even_better() {
        let result = add(2, 2);
        let test2 = {
            let f = 3;
            result + f
        }; //TODO
        let unit = ();
        assert_eq!(test2, unit);
    }
}
