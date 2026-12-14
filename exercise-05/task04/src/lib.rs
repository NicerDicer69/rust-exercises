//! # Aufgabe 4
//!
//! ## Themen:
//! - UTF-16 nach UTF-8 konvertieren
//! - Slices
//! - Wiederholung: Binäre Operatoren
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
//! ## Erklärungen (Disclaimer: Teilweise KI-Generiert und auf Korrektheit überprüft)
//! In dieser Aufgabe soll eine Folge von UTF-16-Codeeinheiten (`u16`) in eine
//! Folge von UTF-8-Bytes (`u8`) umgewandelt werden.
//!
//! Beide Kodierungen stellen Unicode-Codepoints dar, verwenden dafür aber
//! unterschiedliche Verfahren. Ein Unicode-Codepoint ist eine Zahl zwischen
//! `U+0000` und `U+10FFFF`. Nicht jede Zahl in diesem Bereich ist ein
//! gültiger Unicode-Codepoint.
//!
//! ### UTF-16
//!
//! UTF-16 verwendet eine oder zwei 16-Bit-Codeeinheiten pro Codepoint.
//! Eine Codeeinheit entspricht in dieser Aufgabe einem `u16`.
//!
//! - `U+0000` bis `U+D7FF`: Der Codepoint wird direkt als `u16` gespeichert.
//! - `U+D800` bis `U+DFFF`: Dieser Bereich ist für sogenannte Surrogate
//!   reserviert und enthält keine gültigen Unicode-Codepoints.
//! - `U+E000` bis `U+FFFF`: Der Codepoint wird ebenfalls direkt gespeichert.
//! - `U+10000` bis `U+10FFFF`: Der Codepoint wird durch zwei `u16`-Werte
//!   dargestellt, ein sogenanntes Surrogatpaar.
//!
//! Ein Surrogatpaar besteht aus einem High Surrogate (`0xD800` bis `0xDBFF`)
//! und einem Low Surrogate (`0xDC00` bis `0xDFFF`), in genau dieser Reihenfolge.
//!
//! Um aus einem Surrogatpaar den ursprünglichen Codepoint zu erhalten:
//!
//! 1. Vom High Surrogate wird `0xD800` subtrahiert.
//! 2. Vom Low Surrogate wird `0xDC00` subtrahiert.
//! 3. Die verbleibenden zehn Bits des High Surrogate werden um zehn Stellen
//!    nach links verschoben.
//! 4. Beide Ergebnisse werden mit einem bitweisen ODER (`|`) kombiniert.
//! 5. Zum Ergebnis wird `0x10000` addiert.
//!
//! Beispiel: Das Zeichen 🦀 hat den Codepoint `U+1F980` und wird in UTF-16
//! durch die Codeeinheiten `0xD83E` und `0xDD80` dargestellt.
//!
//! ### UTF-8
//!
//! UTF-8 verwendet je nach Größe des Codepoints zwischen einem und vier Bytes.
//! Die Bits des Codepoints werden auf die mit `x` markierten Stellen verteilt.
//! Die übrigen Bits sind fest vorgegeben.
//!
//! ```text
//! Codepoint-Bereich       Anzahl Bytes   Bitmuster
//! U+0000   – U+007F       1              0xxxxxxx
//! U+0080   – U+07FF       2              110xxxxx 10xxxxxx
//! U+0800   – U+FFFF       3              1110xxxx 10xxxxxx 10xxxxxx
//! U+10000  – U+10FFFF     4              11110xxx 10xxxxxx 10xxxxxx 10xxxxxx
//! ```
//!
//! Die `x`-Stellen enthalten die Bits des Codepoints, beginnend mit den
//! höchstwertigen Bits im ersten Byte. Führende Nullen werden ergänzt,
//! falls der Codepoint nicht alle verfügbaren Stellen benötigt.
//!
//! Die festen Bitpräfixe erlauben es, die Länge einer UTF-8-Sequenz zu
//! erkennen:
//!
//! - `0xxxxxxx`: Ein einzelnes Byte.
//! - `110xxxxx`, `1110xxxx`, `11110xxx`: Beginn einer Sequenz aus zwei,
//!   drei beziehungsweise vier Bytes.
//! - `10xxxxxx`: Fortsetzungsbyte einer mehrteiligen Sequenz.
//!
//! Beispiel: Der Codepoint `U+20AC` (das Eurozeichen €) hat die
//! Binärdarstellung `0010 0000 1010 1100`.
//!
//! Für diesen Codepoint werden drei UTF-8-Bytes benötigt. Seine Bits werden
//! von rechts beginnend in Gruppen zu 6, 6 und 4 Bits aufgeteilt:
//!
//! ```text
//! Codepoint:       0010 0000 1010 1100
//! Bitgruppen:      0010 | 000010 | 101100
//! UTF-8-Muster:    1110xxxx 10xxxxxx 10xxxxxx
//! Ergebnis:        11100010 10000010 10101100
//! Hexadezimal:     E2       82       AC
//! ```
//!
//! Zum Erzeugen der Bytes können die Bits des Codepoints mit `>>` verschoben,
//! mit `&` maskiert und mit `|` um die festen Präfixe ergänzt werden.
//!
//! ### Ziel der Aufgabe
//!
//! Implementieren Sie die Konvertierung von UTF-16 nach UTF-8, ohne die fertigen
//! Konvertierungsfunktionen der Rust-Standardbibliothek zu verwenden.
//!
//! Sie sollten dabei insbesondere die Bitoperatoren `&`, `|`, `<<` und `>>`
//! einsetzen.
//! Es ist nicht erlaubt `+`, `-`, `*` oder `/` zu verwenden.
//! Sie werden sehen, dass Sie diese Operatoren für die Lösung nicht brauchen
//! (Bis auf an einer Stelle, da ist ein `+` schon vorgegeben)
//!
//! Sie können davon ausgehen, dass die Eingabe gültiges UTF-16 enthält.
//! Fehlerhafte Surrogatpaare müssen nicht behandelt werden.
//!
//! Sie sollten die Funktionen in der Reihenfolge implementieren, in der sie diesen
//! Hinweisen folgen.
//! Die Lücken, die Sie füllen sollen, werden mit höheren Zeilennummern größer, das
//! ist Absicht.
//!
//! Für die Nerds:
//! Da die Eingabe bereits aus `u16`-Werten besteht, spielt die Byte-Reihenfolge
//! (Endianness) für diese Aufgabe keine Rolle.


/// Diese Funktion prüft, ob ein u16 ein High Surrogate ist
/// Hinweis: Mit dem bitweisen UND setzen wir alle nicht zum potenziellen
/// Surrogate gehörenden Bits auf 0 und behalten die anderen.
/// Dann vergleichen wir mit dem Präfix aller High Surrogates (110110)
fn is_high_surrogate(doublebyte: u16) -> bool {
    doublebyte & 0b1111_1100_0000_0000 == todo!(); //TODO
}

/// Diese Funktion prüft, ob ein u16 ein Low Surrogate ist 
/// Gehen Sie analog zu `is_high_surrogate` vor
fn is_low_surrogate(doublebyte: u16) -> bool {
    todo!() //TODO
}

/// Diese Funktion kombiniert ein High Surrogate und ein Low Surrogate zu einem
/// 32-bit Unicode-Codepoint
fn combine_surrogates(high: u16, low: u16) -> u32 {
    //Anstatt zu subtrahieren, setzen wir die obersten 6 Bits des High Surrogates
    //auf 0 und behalten die restlichen 10 Bits
    let high = high & todo!(); //TODO
    //Analog mit dem Low Surrogate
    let low = todo!(); //TODO
    // Wir casten beide Surrogates zu u32 (das füllt die höheren Bits mit Nullen auf)
    let mut high = todo!(); //TODO
    let low = todo!(); //TODO
    // Wir verschieben das High Surrogate um 10 Stellen nach links
    todo!(); //TODO
    // Wir kombinieren die beiden Surrogates und fügen 0x10000 hinzu
    // Wir hätten hier auch mit bitweisen Operatoren arbeiten können,
    // aber das wäre unnötig kompliziert geworden
    0x10000 + todo!() //TODO
}

/// Diese Funktion übernimmt eine Slice auf `u16`-Werte.
/// Sie gibt den nächsten Unicode-Codepoint im Slice als `u32` zurück.
/// Wurde ein Surrogate-Paar gelesen, gibt sie als zweiten Wert 2 zurück, sonst 1
/// Denken Sie daran, dass wir ein Slice auf `u16` haben.
/// Wir können also indizieren!
fn decode_utf16(text: &[u16]) -> (u32, usize) {
    if is_high_surrogate(todo!()) { //TODO
        if is_low_surrogate(todo!()) { //TODO
            (combine_surrogates(todo!(),todo!()),todo!()) //TODO
        } else {
            panic!("Kein gültiges UTF-16!");
        }
    } else {
        //u16 und u32 sind Copy...
        (text[0] as u32, todo!()) //TODO
    }
}

/// Diese Funktion extrahiert die letzten 6 Bits eines `u32` und
/// addiert 0x80 bzw. stellt das binäre Präfix `10` voran.
/// Außerdem schiebt sie den `remainder` 6 Bits nach rechts.
/// Hinweis: Beim Casten von `u32` zu `u8` werden die höherwertigen
/// Bits verworfen. Das gilt analog für alle Casts zu "kürzeren"
/// Integern
/// Noch ein Hinweis: Denken Sie an den Dereferenzierungsoperator!
fn create_utf8_subsequent_byte(remainder: &mut u32) -> u8 {
    let extract = todo!(); //TODO
    todo!(); //TODO
    extract | todo!() //TODO
}

/// Diese Funktion codiert einen Unicode-Codepoint als UTF-8.
/// Sie gibt entsprechend 1-4 `u8`-Bytes zurück
fn encode_utf8(mut codepoint: u32) -> Vec<u8> {
    let mut result = Vec::new();
    if todo!() == 0{ //TODO
        // `push` fügt am Ende des `Vec`s einen Wert an
        result.push(todo!()); //TODO
    } else if todo!() == 0 { //TODO
        todo!(); //TODO
    } else if todo!() == 0 { //TODO
        todo!(); //TODO
    } else {
        todo!(); //TODO
    }
    result
}

/// Diese Funktion übernimmt einen Slice auf `u16` und gibt einen `String` zurück
/// (Okay, genauer gesagt ein `Result`, aber der `String` darin ist das, was zählt)
/// Orientieren Sie sich bei der Implementation an der Nutzung vom `slicer`
/// aus den Folien!
pub fn utf16_to_utf8(mut text: &[u16]) -> Result<String, std::string::FromUtf8Error> {
    if text.len() < 1 {
        return Ok(String::new());
    }
    let mut result_vec = Vec::new();
    loop {
        let (codepoint, units) = todo!(); //TODO
        // append verkettet `Vec`s
        result_vec.append(todo!()); //TODO
        todo!() //TODO
        if  todo!() {
            break; //TODO
        }
    }
   
    // Lesen Sie die Dokumentation von `from_utf8` in der Referenz der Standardbibliothek
    // https://doc.rust-lang.org/stable/std/string/struct.String.html#method.from_utf8
    String::from_utf8(result_vec)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input() {
        assert_eq!(utf16_to_utf8(&[]).unwrap(), "");
    }

    #[test]
    fn utf8_boundaries() {
        // Both ends of each UTF-8 length range, including the surrogate gap.
        let cases: &[(u32, &[u16], &[u8])] = &[
            (0x0000, &[0x0000], &[0x00]),
            (0x007F, &[0x007F], &[0x7F]),
            (0x0080, &[0x0080], &[0xC2, 0x80]),
            (0x07FF, &[0x07FF], &[0xDF, 0xBF]),
            (0x0800, &[0x0800], &[0xE0, 0xA0, 0x80]),
            (0xD7FF, &[0xD7FF], &[0xED, 0x9F, 0xBF]),
            (0xE000, &[0xE000], &[0xEE, 0x80, 0x80]),
            (0xFFFF, &[0xFFFF], &[0xEF, 0xBF, 0xBF]),
            (0x10000, &[0xD800, 0xDC00], &[0xF0, 0x90, 0x80, 0x80]),
            (0x10FFFF, &[0xDBFF, 0xDFFF], &[0xF4, 0x8F, 0xBF, 0xBF]),
        ];

        for &(codepoint, utf16, utf8) in cases {
            assert_eq!(encode_utf8(codepoint), utf8, "U+{codepoint:04X}");
            assert_eq!(
                utf16_to_utf8(utf16).unwrap().as_bytes(),
                utf8,
                "U+{codepoint:04X}"
            );
        }
    }

    #[test]
    fn surrogate_classification_boundaries() {
        for unit in 0..=u16::MAX {
            assert_eq!(is_high_surrogate(unit), (0xD800..=0xDBFF).contains(&unit));
            assert_eq!(is_low_surrogate(unit), (0xDC00..=0xDFFF).contains(&unit));
        }
    }

    #[test]
    fn decode_consumes_one_or_two_units() {
        assert_eq!(decode_utf16(&[0x0041, 0x0042]), (0x0041, 1));
        assert_eq!(decode_utf16(&[0xE000]), (0xE000, 1));
        assert_eq!(decode_utf16(&[0xD83E, 0xDD80, 0x0041]), (0x1F980, 2));
    }

    #[test]
    fn continuation_byte_extracts_six_bits_and_shifts_remainder() {
        for original in [0, 0x3F, 0x40, 0x20AC, 0x10FFFF] {
            let mut remainder = original;
            let byte = create_utf8_subsequent_byte(&mut remainder);
            assert_eq!(byte, 0x80 | (original & 0x3F) as u8);
            assert_eq!(remainder, original >> 6);
        }
    }

    #[test]
    fn mixed_strings_match_standard_encode_utf16() {
        for expected in [
            "Hello, Rust!\n",
            "Grüße, κόσμε! Привет! 日本語",
            "A\0B\u{feff}C\u{fffd}",
            "e\u{301} 👩\u{200d}💻",
            "🦀",
            "𐀀𠀀🦀\u{10ffff}A😀",
            "\u{7f}\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}",
        ] {
            let input: Vec<u16> = expected.encode_utf16().collect();
            assert_eq!(utf16_to_utf8(&input).unwrap(), expected);
        }
    }

    #[test]
    fn every_unicode_scalar_matches_standard_encode_utf16() {
        // char::from_u32 skips the surrogate range, so all inputs are valid.
        for codepoint in 0..=0x10FFFF {
            let Some(character) = char::from_u32(codepoint) else {
                continue;
            };
            let expected = character.to_string();
            let input: Vec<u16> = expected.encode_utf16().collect();
            assert_eq!(
                utf16_to_utf8(&input).unwrap(),
                expected,
                "U+{codepoint:04X}, UTF-16: {input:04X?}"
            );
        }
    }
}
