//! # Aufgabe 7
//!
//! ## Ziel
//! - Alle Tests werden bestanden
//!
//! ## Themen
//! - Boolesche Operatoren
//! - Bitweise Operatoren
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//! ### Logische oder Boolesche Operatoren
//! Logische Operatoren funktionieren ähnlich wie die Grundrechenarten, nur stehen auf beiden Seiten
//! keine Zahlen, sondern "Wahrheitswerte", also "wahr" (true) oder "falsch" (false). Für die
//! Bedeutung der einzelnen Operatoren und deren Wertetabelle schauen sie in die Folien.
//! Rust unterstützt das logische UND mit `&` als Operator, das logische ODER mit `|`, das logische
//! EXKLUSIV-ODER mit `^` und das logische NICHT mit `!`.
//! Letzteres nimmt immer nur einen Operanden.
//! Mit Klammern lassen sich Ausdrücke wie NAND basteln:
//! ```ignore
//! let a = false;
//! let b = true;
//! let c = ! (a & b);
//! ```
//! ## Bitweise Operatoren
//! Bitweise Operatoren werden nur noch selten genutzt, dennoch ist es wichtig, sie einmal gesehen
//! zu haben und grundsätzlich zu verstehen, wie sie funktionieren.
//! Man kann grob zwischen den logischen bitweisen Operatoren und den Shifts unterscheiden.
//!
//! ### Logische bitweise Operatoren
//! Stehen die Operatoren `&`, `|` und `^` zwischen und `!` vor Integer-Typen, so rechnet der
//! kompilierte Code wie folgt:
//! Die Zahlen werden in ihre Bits zerlegt.
//! Aus `6_u8` würde z.B. `0b00000110` und aus `5_u8` würde `0b00000101`.
//! Man sieht, dass beide Zahlen die gleiche Länge und damit den gleichen Typ haben müssen.
//! Dann wird der dazugehörige logische Operator auf die Bits jeder Stelle angewandt,
//! ähnlich wie bei der schriftlichen Addition oder Subtraktion:
//! ```ignore
//!    00000110
//! &  00000101
//! -----------
//!    00000100
//! ```
//! Das Ergebnis wäre hier `0b00000100` also `4`.
//!
//! Diese Operatoren werden meist auf nicht signierte Integer angewendet, sie funktionieren aber
//! auch für signierte Integer.
//! Dabei steht ein positives Vorzeichen-Bit für "falsch", ein negatives für "wahr".
//!
//! ### Shifts
//! Bei den Shifts wird jedes Bit um eine Stelle verschoben.
//! Wenn nach links geschoben wird, fällt das am weitesten links stehende Bit weg,
//! wenn nach rechts geschoben wird, das am weitesten rechts stehende.
//! Auf der anderen Seite wird mit Nullen aufgefüllt.
//! Ein einzelner Shift nach links entspricht der Multiplikation mit 2, ein einzelner Shift nach
//! rechts entspricht der ganzzahligen Division ohne Rest durch 2.
//! Siehe auch die Folien.

/// Diese Funktion vergleicht zwei Tupel von 3 Booleans und erzeugt eine Panic, wenn ein Paar
/// nicht gleich ist.
pub fn compare_tuple(left: (bool, bool, bool), right: (bool, bool, bool)) -> () {
    // Mit dem Punkt kann auf Elemente eines Tupels zugegriffen werden.
    assert_eq!(left.0, right.0);
    assert_eq!(left.1, right.1);
    assert_eq!(left.2, right.2);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Die Warnungen verschwinden, sobald das `todo` ersetzt wird.
    /// In den folgenden vier Aufgaben, soll jeweils ein Tupel für b (oder a) gefunden werden,
    /// sodass c (oder b) gleich dem rechten Wert in `compare_tuple` ist.
    /// (Stellen Sie sich `compare_tuple` wie ein `assert_eq!` vor)
    #[test]
    #[allow(unused)]
    fn logical_not() {
        let a: (bool, bool, bool) = todo!(); //TODO
        let b = (!a.0, !a.1, !a.2);
        compare_tuple(b, (true, false, false));
    }

    // Die Warnungen verschwinden, sobald das `todo` ersetzt wird.
    #[test]
    #[allow(unused)]
    fn logical_or() {
        let a = (true, false, false);
        let b: (bool, bool, bool) = todo!(); //TODO
        let c = (a.0 | b.0, a.1 | b.1, a.2 | b.2);
        compare_tuple(c, (true, false, true));
    }

    // Die Warnungen verschwinden, sobald das `todo` ersetzt wird.
    #[test]
    #[allow(unused)]
    fn logical_and() {
        let a = (true, false, true);
        let b: (bool, bool, bool) = todo!(); //TODO
        let c = (a.0 & b.0, a.1 & b.1, a.2 & b.2);
        compare_tuple(c, (true, false, false));
    }

    // Die Warnungen verschwinden, sobald das `todo` ersetzt wird.
    #[test]
    #[allow(unused)]
    fn logical_xor() {
        let a = (true, false, true);
        let b: (bool, bool, bool) = todo!(); //TODO
        let c = (a.0 ^ b.0, a.1 ^ b.1, a.2 ^ b.2);
        compare_tuple(c, (false, false, true));
    }

    /// Was ist das Ergebnis von a & b?
    #[test]
    #[allow(unused)]
    fn bitwise_and() {
        let a: u8 = 74;
        let b: u8 = 19;
        let c: u8 = a & b;
        let d: u8 = todo!(); //TODO
        assert_eq!(c, d);
    }

    /// Welchen Wert muss b annehmen? (mehrere Lösungen möglich!)
    #[test]
    #[allow(unused)]
    fn bitwise_or() {
        let a: u8 = 18;
        let b: u8 = todo!(); //TODO
        let c: u8 = a | b;
        let d: u8 = 23;
        assert_eq!(c, d);
    }

    /// Was ist das Ergebnis von a ^ b?
    #[test]
    #[allow(unused)]
    fn bitwise_xor() {
        let a: u8 = 27;
        let b: u8 = 80;
        let c: u8 = a ^ b;
        let d: u8 = todo!(); //TODO
        assert_eq!(c, d);
    }

    /// Wie oft müssen wir nach links schieben?
    #[test]
    #[allow(unused)]
    fn shift_left() {
        let a: u8 = 5;
        let b: u8 = todo!(); //TODO
        let c: u8 = a << b;
        let d = 160;
        assert_eq!(c, d);
    }

    /// Was ist das Ergebnis des Schiebens nach rechts?
    #[test]
    #[allow(unused)]
    fn shift_right() {
        let a: u8 = 200;
        let b: u8 = 3;
        let c: u8 = a >> b;
        let d: u8 = todo!(); //TODO
        assert_eq!(c, d);
    }
}
