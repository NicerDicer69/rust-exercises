//! # Aufgabe 11
//!
//! ## Ziel
//! - Alle Tests werden bestanden
//!
//! ## Themen
//! - Schleifen mit `loop`
//! - Schleifen mit `while`
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//!
//! ### Schleifen mit "loop"
//! Rust stellt für Schleifen das Schlüsselwort `loop` bereit.
//! Im Gegensatz zu vielen anderen Programmiersprachen haben Schleifen mit `loop` kein
//! *Abbruchkriterium*, der Block, der dem `loop`-Schlüsselwort folgt wird so lange wiederholt, bis
//! in seinem Inneren ein `break` erreicht wird.
//!
//! Der Block hinter dem `loop` ist ein Block wie jeder andere Block auch.
//! Damit kann er also als Ausdruck gesehen werden und einen Rückgabewert haben.
//! Aus diesem Grunde können wir dem `break` einen Ausdruck mitgeben, der dann der Rückgabewert des
//! `loop` entspricht.
//! Der Compiler achtet dabei auf die Typen, deshalb wird das folgende Beispiel nicht kompilieren:
//! ```ignore
//! let mut a = 6;
//! let mut b = 2;
//! let t = loop {
//!     a -= 2;
//!     if a < b { break "hallo" };
//!     b += 5;
//!     if b > 20 { break 7 };
//! }
//! ```
//!
//! ### Schleifen mit "while"
//! Von der Struktur her funktionieren Schleifen mit `while` wie Verzweigungen mit `if` ohne `else`:
//! - Nach dem Schlüsselwort `while` folgt ein Ausdruck, der einen booleschen Wert zurückgibt
//! - Nach diesem Ausdruck folgt ein Block
//!
//! Der Ausdruck und der Block folgen den gleichen Regeln wie sonst auch.
//! Allerdings hat der Block und das `while` keinen Rückgabewert, weil die Schleife auch null mal
//! durchlaufen werden kann.
//! Der Ausdruck wird vor jedem (potenziellen) Durchlauf der Schleife/Ausführen des Blocks einmal
//! ausgewertet, es können also auch Seiteneffekte auftreten.
//!
//! ### Hinweis zu den Aufgaben: Der Modulo-Operator
//! Eine Rechenart, die in der Informatik stärker verbreitet ist, als in anderen Bereichen, ist das
//! Modulo.
//! Sein Ergebnis entspricht dem *Rest bei der ganzzahligen Division*.
//! In Programmiersprachen wird meist das Prozentzeichen `%` für den Operator verwendet, so auch in
//! Rust.
//! In der Mathematik schreibt man meist "mod"
//! `5 mod 2` (in Rust `5 % 2`) ergibt zum Beispiel `1`, da 1 der Rest der Division `5 : 2` ist.
//! Ist `m` ein Teiler von `n`, so gilt `n mod m = 0`.
//!

/// Die folgende Funktion soll für eine übergebene Ganzzahl die Anzahl ihrer Teiler (ausgenommen 1
/// und sich selber) bestimmen.
/// Bei Primzahlen sollte sie also `0` zurückgeben.
/// Vervollständigen Sie die Funktion.
#[allow(unused)]
fn divider_count(n: u64) -> u8 {
    let mut test_divider = n;
    let mut count = 0;
    while test_divider > 2 {
        test_divider -= 1;
        todo!(); //TODO
    }
    count
}

/// Der Euklidische Algorithmus (in seiner modernen Version) ermöglicht es, auf einfache Weise den
/// größten gemeinsamen Teiler zweier natürlicher Zahlen zu berechnen. Dabei werden die beiden
/// Zahlen zunächst mit Rest dividiert.
/// Dach wird der Divisor der letzten Division so lange durch den Rest der letzten Division
/// dividiert, bis der Rest 0 ist.
/// Dann ist der letzte Divisor der größte gemeinsame Teiler.
/// Beispiel. Gesucht wird der ggT von 98 und 10:
/// - `98 : 10 = 9 Rest 8`
/// - `10 : 8 = 1 Rest 2`
/// - `8 : 2 = 4 Rest 0`
///
/// Der ggT ist also `2`.
/// Vervollständigen Sie die folgende Funktion, die den euklidischen Algorithmus implementiert:
#[allow(unused)]
fn lcd_euclidian(a: u64, b: u64) -> u64 {
    let mut dividend = a;
    let mut divisor = b;
    loop {
        //Der Rückgabewert dieses Blockes ist der Rückgabewert der Funktion!
        let quotient = dividend / divisor;
        let remainder = dividend % divisor;
        if todo!() {
            //TODO
            break todo!(); //TODO
        }
        todo!(); //TODO
    }
}

/// Die Eulersche Phi-Funktion gibt für eine natürliche Zahl `n` an, wie viele natürliche Zahlen `m` mit `1 <= m <=n` es
/// gibt, die keine gemeinsamen Teiler zu n haben, bei denen also der größte gemeinsame Teiler von
/// `m` und `n` gleich `1` ist.
/// Ist `n` eine Primzahl, so gilt `phi(n) = n - 1`
/// Vervollständigen Sie die folgende Funktion, die die Eulersche Phi-Funktion implementiert:
#[allow(unused)]
fn eulers_totient_function(n: u64) -> u64 {
    let mut m = n;
    let mut count = 0;
    while todo!() {
        //TODO
        if lcd_euclidian(n, m) == 1 {
            todo!(); //TODO
        }
        todo!() //TODO
    }
    count
}

//Auch hier: Finger weg von den Tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divider_count() {
        assert_eq!(divider_count(2), 0);
        assert_eq!(divider_count(3), 0);
        assert_eq!(divider_count(4), 1);
        assert_eq!(divider_count(5), 0);
        assert_eq!(divider_count(6), 2);
        assert_eq!(divider_count(7), 0);
        assert_eq!(divider_count(8), 2);
        assert_eq!(divider_count(9), 1);
        assert_eq!(divider_count(10), 2);
        assert_eq!(divider_count(18), 4);
        assert_eq!(divider_count(23), 0);
        assert_eq!(divider_count(24), 6);
    }
    #[test]
    fn test_lcd_euclidian() {
        let cases = [
            (1, 1, 1),
            (1, 7, 1),
            (7, 7, 7),
            (12, 4, 4),
            (98, 10, 2),
            (48, 18, 6),
            (54, 24, 6),
            (35, 64, 1),
            (17, 13, 1),
            (21, 14, 7),
        ];

        for (a, b, expected) in cases {
            assert_eq!(lcd_euclidian(a, b), expected, "ggT({a}, {b})");
            assert_eq!(lcd_euclidian(b, a), expected, "ggT({b}, {a})");
        }
    }

    #[test]
    fn test_eulers_totient_function() {
        let cases = [
            (1, 1),
            (2, 1),
            (3, 2),
            (5, 4),
            (7, 6),
            (13, 12),
            (4, 2),
            (8, 4),
            (9, 6),
            (16, 8),
            (25, 20),
            (6, 2),
            (10, 4),
            (12, 4),
            (15, 8),
            (18, 6),
            (24, 8),
            (30, 8),
            (36, 12),
        ];

        for (n, expected) in cases {
            assert_eq!(eulers_totient_function(n), expected, "phi({n})");
        }
    }
}
