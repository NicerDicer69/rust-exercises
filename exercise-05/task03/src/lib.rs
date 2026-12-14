//! # Aufgabe 03
//!
//! ## Thema
//! - Veränderliche String Slices
//!
//! ## Ziel
//! - Der Code kompiliert und alle Tests werden bestanden
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Erklärungen
//! In Rust sind "String slices" nicht so einfach mutable, selbst wenn sie vom Typ `&mut str` sind.
//! Das Problem liegt nicht am Speicherort oder an der Referenz, sondern an der Tatsache, dass sich
//! Zeichenketten in Rust nicht indexieren lassen.
//!
//! Der folgende Code wird nicht kompilieren:
//! ```ignore
//! let mut string = String::from("UTF-8 text");
//! let mut_slice = &mut string[..];
//! slice[2] = 'I';
//! ```
//! Das Problem ist hier nicht `mut`, sondern die Tatsache, das Rust direkte Zugriffe über einen
//! Index auf String slices verbietet.
//! Ein weiteres potentielles Problem wären Fälle, in denen z.B. 1-Byte-Zeichen durch 3-Byte-Zeichen
//! ersetzt werden, da Slices nicht wachsen können.
//!
//! Um zu demonstrieren, dass veränderliche Zeichenketten in Rust durchaus möglich sind, nutzen wir
//! in dieser Aufgabe eine Erweiterung (eine sogenannte "Crate") namens "ascii".
//! Diese Crate stellt uns Zeichenketten zur Verfügung, die immer gültiges ASCII sein müssen.
//! Der "American Standard Code for Information Interchange" definiert nur 128 Zeichen, ein Zeichen
//! passt also auf 7 Bits und damit ein Byte.
//! Definiert ist nur ein minimales Alphabet, es gibt keine Umlaute, keine Akzente und keine
//! nicht-lateinischen Schriftsysteme.
//! (Dafür sind eine Menge Steuerzeichen definiert, die Ursprünglich für den Einsatz in
//! Fernschreibern (Teletypes) verwendet wurden.
//! Diese Geräte waren zeitweise die wichtigste Schnittstelle zwischen Mensch und Maschine, aus
//! diesem Grund heißen die Terminals unter Linux und ähnlichen Betriebssystemen immer noch "tty".)
//! Die ersten 128 Unicode-Codepoints sind identisch zu ASCII, sodass gültiges ASCII auch gültiges
//! UTF-8 ist.
//! 
//! Die Crate "ascii" definiert unter anderem die folgenden Typen:
//! - `AsciiString` als Gegenstück zu `String`
//! [Dokumentation](https://docs.rs/ascii/latest/ascii/struct.AsciiString.html)
//! - `AsciiStr` als Gegenstück zu `str`
//! [Dokumentation](https://docs.rs/ascii/latest/ascii/struct.AsciiStr.html)
//! - `AsciiChar` als Gegenstück zu `char`
//! [Dokumentation](https://docs.rs/ascii/latest/ascii/enum.AsciiChar.html)
//!

use ascii::*;

/// Erstellen Sie eine Funktion, die alle Vokale einer ASCII Slice einheitlich durch 'e' ersetzt.
/// Groß- und Kleinschreibung soll unverändert bleiben.
/// Wenn Sie einen normalen Char in einen AsciiChar umwandeln wollen, können Sie
/// `AsciiChar::new(char)` verwenden
/// Noch ein Tipp: Nutzen Sie den Derenfenzierungs-Operator (*)
#[allow(unused)]
fn eeeee(slice: &mut AsciiStr) {
    todo!() //TODO!
}

/// Erstellen Sie eine Funktion, die bei allen ASCII Slices, die länger als sieben Zeichen sind,
/// die Zeichen 5-7 durch "Tee" ersetzt
#[allow(unused)]
fn only_the_finest_leaves(slice: &mut AsciiStr) {
    todo!() //TODO!
}

/// Erstellen Sie eine Funktion, die den Parameter in eine mutable Variable (vom Typ AsciiString!!!)
/// kopiert, eine veränderliche Slice auf diese Variable erstellt und mit
/// dieser die beiden anderen Funktionen aufruft.
/// Am Schluss soll die mutable Variable zurückgegeben werden.
#[allow(unused)]
fn silly_replacements(text: AsciiString) -> AsciiString {
    todo!() //TODO!
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eeeee_replaces_lowercase_and_uppercase_vowels() {
        let mut text = AsciiString::from_ascii("aeiouAEIOU").unwrap();
        eeeee(&mut text[..]);
        assert_eq!(text.as_str(), "eeeeeEEEEE");
    }

    #[test]
    fn eeeee_preserves_other_ascii_characters() {
        let input = "bcdfghjklmnpqrstvwxyzBCDFGHJKLMNPQRSTVWXYZ 0123456789!?\t\n\0";
        let mut text = AsciiString::from_ascii(input).unwrap();
        eeeee(&mut text[..]);
        assert_eq!(text.as_str(), input);
    }

    #[test]
    fn eeeee_handles_empty_and_mixed_text() {
        for (input, expected) in [("", ""), ("Hallo, Rust!", "Helle, Rest!")] {
            let mut text = AsciiString::from_ascii(input).unwrap();
            eeeee(&mut text[..]);
            assert_eq!(text.as_str(), expected, "Eingabe: {input:?}");
        }
    }

    #[test]
    fn eeeee_changes_only_the_borrowed_slice() {
        let mut text = AsciiString::from_ascii("A|Hallo|U").unwrap();
        eeeee(&mut text[2..7]);
        assert_eq!(text.as_str(), "A|Helle|U");
    }

    #[test]
    fn only_the_finest_leaves_preserves_at_most_seven_characters() {
        for input in ["", "1", "12", "123", "1234", "12345", "123456", "1234567"] {
            let mut text = AsciiString::from_ascii(input).unwrap();
            only_the_finest_leaves(&mut text[..]);
            assert_eq!(text.as_str(), input, "Eingabe: {input:?}");
        }
    }

    #[test]
    fn only_the_finest_leaves_replaces_characters_five_through_seven() {
        for (input, expected) in [
            ("12345678", "1234Tee8"),
            ("abcdefghijk", "abcdTeehijk"),
            ("        ", "    Tee "),
        ] {
            let mut text = AsciiString::from_ascii(input).unwrap();
            only_the_finest_leaves(&mut text[..]);
            assert_eq!(text.as_str(), expected, "Eingabe: {input:?}");
        }
    }

    #[test]
    fn only_the_finest_leaves_uses_the_borrowed_slices_positions_and_length() {
        let mut text = AsciiString::from_ascii("<12345678>").unwrap();
        only_the_finest_leaves(&mut text[1..9]);
        assert_eq!(text.as_str(), "<1234Tee8>");

        let mut text = AsciiString::from_ascii("<1234567>").unwrap();
        only_the_finest_leaves(&mut text[1..8]);
        assert_eq!(text.as_str(), "<1234567>");
    }

    #[test]
    fn silly_replacements_returns_the_combined_replacements() {
        for (input, expected) in [
            ("", ""),
            ("A", "E"),
            ("AEIOUae", "EEEEEee"),
            ("AEIOUaei", "EEEETeee"),
            ("Hallo, Rust!", "HellTeeRest!"),
            ("1234567890", "1234Tee890"),
        ] {
            let text = AsciiString::from_ascii(input).unwrap();
            let result: AsciiString = silly_replacements(text);
            assert_eq!(result.as_str(), expected, "Eingabe: {input:?}");
        }
    }
}
