//! # Aufgabe 6
//!
//! ## Ziel
//! - Alle Tests werden bestanden
//!
//! ## Themen
//! - Format Strings (println! ohne println!)
//! - Tupel (Einführung)
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//! Mit `println!` können Variablen in die Programmausgabe geschrieben werden.
//! In der Regel erscheinen sie in der Konsole/auf dem Terminal.
//! `println!` ist ein sogenanntes Makro, fürs Erste können Sie es wie eine Anweisung behandeln.
//! Der erste Parameter von `println!` ist ein sogenannter "Format String".
//! Wie alle Zeichenketten wird er in Anführungszeichen gesetzt.
//! Das Besondere sind die sogenannten Parameter:
//! Paare von geschweiften Klammern werden durch die Werte von Variablen oder durch direkte Angaben
//! ersetzt.
//! ```ignore
//! // Gibt "Der Wert ist 4" aus
//! println!("Der Wert ist {}", 4);
//! ```
//! Innerhalb von `println!` müssen nach dem Format String so viele Parameter folgen, wie es "leere"
//! geschweifte Klammernpaare gibt (mehr dazu später).
//! Die Werte werden in der Reihenfolge ersetzt, in der sie angegeben werden.
//! ```ignore
//! let t = 42;
//! // Gibt "Die Antwort ist 42!" aus
//! println!("Die {} ist {}!", "Antwort", t);
//! ```
//! Es ist auch möglich, die Parameter direkt zu benennen.
//! Dabei wird der Name einer Variable in die geschweiften Klammern gesetzt.
//! Diese Parameter zählen bei den notwendigen Parametern hinter dem Format String nicht mit.
//! ```ignore
//! let t = 42;
//! // Gibt "Die Antwort ist 42!" aus
//! println!("Die {} ist {t}!", "Antwort");
//! ```
//! Es ist möglich, bestimmte "Ausgabeformate" anzugeben.
//! Dabei wird vor der schließenden Klammer ein `:` gefolgt von sogenannten Flags hinzugefügt.
//! Eine Flag ist `?`, die "mehr Informationen" ausgibt (debug), bei unseren Typen bisher aber noch
//! großen Effekt hat. Bei Zeichenketten bewirkt `?`, dass die Anführungszeichen mit ausgegeben
//! werden.
//! ```ignore
//! let t = 42;
//! // Gibt `Die "Antwort" ist 42!` aus
//! println!("Die {:?} ist {t:?}!", "Antwort");
//! ```
//! Ein Datentyp, bei dem `?` etwas bewirkt, sind Tupel. Tupel speichern mehrere Werte zusammen ab.
//! Die Werte dürfen verschiedene Typen haben.
//! ```ignore
//! // Diese Variable hat den Typ `(i32, char)`
//! let tuple = (7, 'f');
//! println!("{:?}",f); // Gibt `(7, 'f')` aus
//! ```
//!
//! Bei Ganzzahlen kann man die Flags `b`, `o` und `x` für Binär-, Oktal- und Hexadezimaldarstellung
//! verwenden. Ein `#` fügt ein charakteristisches Prefix hinzu.
//!
//! ```ignore
//! let t = 42;
//! // Gibt "Die Antwort ist 0b101010!" aus
//! println!("Die {} ist {t:#b}!", "Antwort");
//! // Gibt "Die Antwort ist 2a!" aus
//! println!("Die {} ist {t:x}!", "Antwort");
//! ```
//! Eine Übersicht über mögliche Flags findet sich unter
//! [https://doc.rust-lang.org/std/fmt/](https://doc.rust-lang.org/std/fmt/)
//!
//! Da sich die "Ausgabe" schlecht überprüfen lässt, verwenden wir in dieser Übung `format!`.
//! Es funktioniert wie `println!` ist aber ein Ausdruck und keine Anweisung.
//! `format!` gibt die Zeichenkette zurück, die `println!` in die Ausgabe schreiben würde.
//! ```ignore
//! let t = 42;
//! let s = format!("Die {} ist {t}!", "Antwort");
//! // Gibt "Die Antwort ist 42!" aus
//! println!("{}",s);
//! ```

// Die nächsten drei Zeilen Code bitte ignorieren, er ist nur da, damit es etwas zum Testen gibt.
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn simple() {
        let result = add(2, 2); // result = 4
        // Das `todo!()` ist ein Platzhalter, es muss ersetzt werden
        let test = format!(todo!(), result); //TODO
        assert_eq!(test, "4");
    }

    #[test]
    fn count() {
        let f = 3.14;
        let s = "Pi";
        let test = format!(todo!()); //TODO
        assert_eq!("Pi ist ungefähr 3.14", test);
    }

    #[test]
    fn named() {
        // Dieser Typ stellt ein einzelnes Zeichen (engl. "character") dar
        let a: char = 'a';
        let o: char = 'o';
        let test = format!("Namen sind das {a} und {o}", a, o); //TODO
        assert_eq!("Namen sind das a und o", test);
    }

    #[test]
    fn flags() {
        let h = 153;
        let test = format!("In Rust hat man schnell {h} Probleme"); //TODO
        assert_eq!("In Rust hat man schnell 0x99 Probleme", test)
    }

    #[test]
    fn tuple() {
        let t = ("Pech", 'S', add(2, 3));
        let test = format!(todo!(), t); //TODO
        // Die rückwärtsgerichteten Schrägstriche oder "Backslashs" sorgen hier dafür, dass die
        // Anführungszeichen rund um 'Pech' die Zeichenkette vom Assert nicht beenden, sondern als
        // Anführungszeichen-Zeichen in die Zeichenkette übernommen werden. Man sagt, dass die
        // Anführungszeichen "maskiert" oder "escaped" werden.
        assert_eq!("(\"Pech\", 'S', 5)", test);
    }
}
