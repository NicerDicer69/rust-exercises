//! # Aufgabe 10
//!
//! ## Ziel
//! - Alle Tests werden bestanden
//!
//! ## Themen
//! - Verzweigungen
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//!
//! In Rust können Sie Verzweigungen mit `if` und `else` realisieren.
//! Nach dem `if` muss ein Ausdruck folgen, der einen booleschen Wert (wahr/falsch) zurückgibt,
//! der also vom Typ `bool` ist.
//! So etwas wie hier
//! ```ignore
//! let b = -4;
//! if b {
//! // irgendwas
//! }
//! ```
//! wird zu einem Kompilierfehler führen.
//! Im Gegensatz dazu wird Folgendes funktionieren:
//! ```ignore
//! let b = true
//! if b {
//! //wird definitiv ausgeführt werden, da b direkt davor auf `true` gesetzt
//! }
//! ```
//! Die Vergleichsoperatoren `== `, `!=`, `<`, `>`, `<=` und `>=` erzeugen boolesche Werte.
//! Wenn sie mehrere boolesche Ausdrücke zusammenfassen wollen, sollten Sie meist nicht `&` und `|`,
//! sondern `&&` und `||` verwenden.
//! Letztere sind nämlich "lazy": Ihre rechte Seite wird nur dann ausgewertet, wenn die linke Seite
//! das Ergebnis nicht schon vorbestimmt hat:
//! - Ist die linke Seite von `&&` bereits `false`, besteht keine Chance, dass das logische UND noch
//! `true` zurückgeben kann. Die rechte Seite wird nicht mehr ausgewertet und `false` zurückgegeben
//! - Ist die linke Seite von `||` bereits `true`, wird das ODER immer `true` zurückgeben. Auch hier
//! wird die rechte Seite nicht mehr ausgewertet.
//!
//! In seltenen Fällen können `&&` und `||` aber auch nicht das gewünschte Verhalten ergeben. Das
//! ist insbesondere bei sogenannten "Seiteneffekten" der Fall. Nehmen wir an, dass `a` deklariert
//! wurde und bereits einen Wert hat:
//! ```ignore
//! let mut b = 3;
//! if a >=4 && { b = b + 4; a < 20 } {
//!   // irgendwas
//! }
//! ```
//! (Sie werden sich dieses Snippet eventuell mehrfach durchlesen müssen.
//! Das ist am Anfang völlig normal, nehmen Sie sich die Zeit und schauen sie nochmal, was bereits
//! zu Blöcken und Ausdrücken geschrieben wurde)
//! Wenn in diesem Snippet `a` kleiner ist als vier, wird der Block nach dem `&&` gar nicht erst
//! ausgeführt und `b` nicht geändert.
//! Der Wert von `b` hängt hier also von `a` ab, ohne dass das mit einem eigenen `if` oder Ähnlichem
//! markiert wurde (Das nennt man einen "Seiteneffekt").
//! Würden Sie stattdessen `&` verwenden, würde der Block immer ausgeführt werden.
//!
//! Je länger die Ausdrücke beim `if` werden, desto mehr lohnt sich der Einsatz von Klammern, auch
//! wenn sie der Compiler nicht unbedingt verlangt!
//!
//! Nach dem booleschen Ausdruck, der dem `if` folgt, folgt ein Block.
//! Die üblichen Regeln für Blöcke und Scopes finden Anwendung.
//! Auch nach dem `else` folgt ein Block.
//! Folgt dem `if`-Block kein `else`, passiert nichts, wenn der `if`-Ausdruck `false` zurückgab.
//!
//! In Rust ist eine Struktur mit `if` (und eventuell `else`) selber ein Ausdruck und kann also z.B.
//! Variablen zugewiesen werden.
//! Sie sollten aber bedenken, dass irgendwann die Lesbarkeit abnimmt und es nicht übertreiben:
//! ```ignore
//! // a und b seien deklariert und initialisiert...
//! let c = if a > 4 || b == 'c' {
//!     if a < 70 { if b == 'd' { 7 } else { a*2 } } else { 0 }
//! } else {
//!     a * if b == 'q' { 2 } else { -1 }
//! }; // Bonusfrage: Welche Blöcke werden nie erreicht....
//! ```
//! Wenn Sie `if` als Ausdruck verwenden, dürfen Sie das `else` nicht weglassen!
//! Das folgende Beispiel wird nicht kompilieren:
//! ```ignore
//! // a sei deklariert und initialisiert...
//! let b = if a > 6 { 'f' }; // Welchen Wert hat b, wenn a <=6 ?!?
//! ```
//!
//! ### Zu den Aufgaben:
//!
//! Sie müssen kleine Funktionen implementieren.
//! Wie genau Funktionen funktionieren, werden wir später betrachten, fürs erste ist wichtig, dass
//! Sie die Parameter wie deklarierte und initialisierte Variablen verwenden können.
//! Bei dieser Funktion:
//! ```ignore
//! fn beispiel(parameter1: i32, parameter2: char) -> char {
//!     // das hier ist das Innere des Blockes der Funktion
//!     if parameter1 > 0 {
//!         // Dinge passieren
//!     }
//!     'c'
//! }
//! ```
//! können Sie im Inneren des Blockes der Funktion auf `parameter1` mit dem Typ `i32`
//! und `parameter2` vom Typ `char` zugreifen. (Beide sind nicht mutable!)
//! Die Deklaration und Initialisierung erfolgt außerhalb in den Tests.
//! Der Rückgabewert einer Funktion ist der Rückgabewert des Blocks.
//! Er muss den Typ haben, der rechts vom Pfeil steht.
//! In unserem Beispiel ist dieser Typ `char` und der Rückgabewert `'c'`
//! Alles Weitere finden Sie in den Kommentaren zu den einzelnen Funktionen.

/// Diese Funktion soll `'a'` zurückgeben, wenn `a` gleich `'f'` ist und 'b' nicht `'x'` ist.
/// Ist 'b' gleich `'x'`, soll `'b'` zurückgegeben werden.
/// Ansonsten soll `'c'` zurückgegeben werden
#[allow(unused)]
pub fn chartest(a: char, b: char) -> char {
    todo!()
}

/// Diese Funktion soll `true` zurückgeben, wenn `value` zwischen `low` und `high` liegt, sonst
/// `false`.
/// Die Grenzen sind inklusiv, ist `value` gleich `low` soll `true` zurückgegeben werden.
/// Sie müssen den Fall, dass `high` kleiner ist als `low` nicht behandeln.
#[allow(unused)]
pub fn between(value: i32, low: i32, high: i32) -> bool {
    todo!()
}

/// Diese Funktion soll `1` zurückgeben, wenn `first` den zweithöchsten Wert hat,
/// `2`, wenn `second` den zweithöchsten Wert hat und `3`, wenn `third` den zweithöchsten
/// Wert hat.
/// Gleichstände müssen nicht aufgelöst werden, es ist egal, welche Zahl dann zurückgegeben wird.
#[allow(unused)]
pub fn second_biggest(first: u64, second: u64, third: u64) -> u8 {
    todo!()
}

// In dieser Aufgabe: Finger weg von den Tests!
// Versuchen Sie, ihre Funktionen so anzupassen, dass die Tests durchgehen.
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn chartest_a() {
        let result = chartest('f', 'q');
        assert_eq!(result, 'a');
    }
    #[test]
    fn chartest_b() {
        let result = chartest('f', 'x');
        assert_eq!(result, 'b');
        let result = chartest('s', 'x');
        assert_eq!(result, 'b');
    }
    #[test]
    fn chartest_c() {
        let result = chartest('a', 'z');
        assert_eq!(result, 'c');
        let result = chartest('t', 'j');
        assert_eq!(result, 'c');
    }

    #[test]
    fn between_between() {
        let result = between(3, 1, 5);
        assert!(result);
        let result = between(-2, -2, 0);
        assert!(result);
    }
    #[test]
    fn not_between() {
        let result = between(7, 15, 28);
        assert!(!result);
        let result = between(-3, -20, -5);
        assert!(!result);
    }

    #[test]
    fn second_biggest_first() {
        let result = second_biggest(3, 1, 20);
        assert_eq!(result, 1);
        let result = second_biggest(70, 110, 20);
        assert_eq!(result, 1);
    }
    #[test]
    fn second_biggest_second() {
        let result = second_biggest(4, 10, 70);
        assert_eq!(result, 2);
        let result = second_biggest(81, 40, 10);
        assert_eq!(result, 2);
    }
    #[test]
    fn second_biggest_third() {
        let result = second_biggest(3, 1000, 717);
        assert_eq!(result, 3);
        let result = second_biggest(3141, 72, 1024);
        assert_eq!(result, 3);
    }
}
