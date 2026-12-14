//! # Aufgabe 12
//!
//! ## Ziel
//! - Alle Tests werden bestanden
//!
//! ## Themen
//! - Schleifen mit `for`
//! - Listen mit `Vec`
//! - Ranges mit `..`
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//! ### Schleifen mit "for"
//! Die Syntax von Schleifen mit `for` unterscheidet sich von den Kontrollstrukturen, die wir bisher
//! gesehen haben: `for <Name> in <Ausdruck> <Block>`.
//! Dabei sind `for` und `in` feste Schlüsselwörter.
//! `<Name>` ist der Name einer Variablen (in Wirklichkeit ist es komplizierter, aber da fehlen noch
//! die Grundlagen ...).
//! Diese Variable steht innerhalb des `<Block>` zur Verfügung, als wäre sie dort mit `let`
//! deklariert worden.
//! Ist der Name außerhalb der Schleife bereits als Variable deklariert worden, wird die äußere
//! Variable "shadowed":
//! ```ignore
//! let i = 9;
//! for i in 1..=5 {
//!     // Wird niemals "9" ausgeben...
//!     println!("{i}");
//! }
//! ```
//! Innerhalb des Blocks hat die Variable immer den Wert der aktuellen Iteration.
//!
//! Der `<Ausdruck>` muss "iterierbar" sein.
//! Wir werden später noch im Detail beleuchten, was das bedeutet und schauen uns zunächst zwei
//! Typen an, die iterierbar sind:
//!
//! ### Listen mit "Vec"
//! Ein `Vec` speichert mehrere Werte, für die folgendes gilt:
//! - sie müssen denselben Typ haben
//! - sie werden im Arbeitsspeicher nebeneinander gespeichert
//! - es gibt (ausgenommen die Größe des verfügbaren Arbeitsspeichers) keine Vorschriften, wie viele
//! Werte gespeichert werden (können)
//!
//! Auch hier werden wir uns die Details noch mal später anschauen.
//! Für diese Aufgabe schauen wir uns zunächst eine einfache Methode an, mit der ein `Vec` erzeugt
//! werden kann: das Makro `vec!`:
//! ```ignore
//! let list = vec! [ 4, 3, 2 ];
//! for number in list {
//!     println!("{number}");
//! }
//! //Ausgabe:
//! // 4
//! // 3
//! // 2
//! ```
//! Für das Makro brauchen Sie, im Gegensatz zu `println!`, eckige statt runde Klammern.
//! Die Werte werden durch Kommata getrennt, Sie können so viele Werte angeben wie Sie wollen, es
//! müsen aber Werte vom gleichen Typ sein.
//!
//! Wie im Beispiel gesehen, hat der `<Name>` bei einem `for` über einen `Vec` nacheinander die
//! Werte der einzelnen Elemente.
//! Die Schleife läuft für jedes Element des `Vec` einmal.
//!
//! ### Ranges mit ".."
//! Eine (iterierbare) Range ist eine geordnete Menge von Werten, bei denen der Abstand zum "vorherigen" und
//! "nächsten" Element für alle Werte (außer die äußersten) immer gleich groß ist.
//! Eine Range wird durch ihre "Bounds", also ihre Grenzen definiert.
//! Der Abstand ergibt sich aus dem Typen, den die Bounds haben.
//! Der obere Bound kann inklusiv oder exklusiv sein, der untere Bound ist in Rust immer inklusiv.
//! "Inklusiv" bedeutet, dass der Bound selbst Teil der Menge ist, bei einem "exklusiven" Bound
//! ist nur der Vorgänger/Nachfolger Teil der Menge.
//! In Rust werden Ranges mit dem `..`-Operator definiert.
//! Soll der obere Bound inklusiv sein, folgt ein Gleichheitszeichen: `..=`.
//! Beide Bounds können auch weggelassen werden, wodurch eine "unbounded Range" entsteht.
//! Fehlt der untere Bound, kann über so eine Range nicht iteriert werden.
//! Fehlt nur der obere Bound, so wird über die Range so lange iteriert, bis der maximale Wert für
//! den Typen des Bounds erreicht wird:
//! ```ignore
//! // kompiliert nicht
//! for i in .. {
//!     // irgendwas
//! }
//! // kompiliert ebenfalls nicht
//! for i in ..7 {
//!     // irgendwas
//! }
//! // geht bis 126:
//! for j in 0_i8.. {
//!     println!("{j}");
//! }
//! ```
//! Unbounded Ranges können nicht inklusiv sein
//! ```ignore
//! // kompiliert mal wieder nicht
//! for j in 0_i8..= {
//!     println!("{j}");
//! }
//! ```
//! Die Schleife wird für jedes Element der Range einmal ausgeführt, wobei `<Name>` immer den Wert
//! des aktuellen Elements der Menge hat.
//!

/// Vervollständigen sie die Funktion so, dass die Summe der Elemente des `Vec`
/// zurückgegeben wird:
#[allow(unused)]
fn test_sum() -> i64 {
    let elemente = vec![10, 17, 8, 5];
    let mut sum = todo!(); //TODO
    for todo!() in todo!() {
        //TODO
        todo!(); //TODO
    }
    sum
}

/// Vervollständigen Sie die Funktion so, dass sie für eine gegebene natürliche Zahl `n` die Quersumme
/// bildet.
/// Tipp 1: Nutzen sie ihr Wissen über die "fünfte Grundrechenart" aus der letzten Aufgabe
/// Tipp 2: Für Potenzen können sie `<Basis>.pow(<Exponent>)` verwenden, also z.B.
/// ```
/// let a: i32 = 2;
/// let b = a.pow(3);
/// assert_eq!(b,8);
/// ```
/// Die Basis muss einen von Ihnen angegeben Typ haben, sonst meckert der Compiler.
/// Ist sie ein Literal (also keine Variable) müssen sie einen Typ mit Unterstrich angeben,
/// ```
/// // let b = 10.pow(2); würde nicht funktionieren
/// let b = 10_u32.pow(2);
/// assert_eq!(b,100);
/// ```
#[allow(unused)]
fn sum_of_the_digits(n: u32) -> u32 {
    if n == 0 {
        return 0;
    } //um eine Panic im nächsten Schritt zu vermeiden
    let digits = n.ilog10() + 1; //Ermittelt die Anzahl der Stellen
    let mut remaining_n = n;
    let mut sum_of_the_digits = 0;
    for todo!() in todo!() {
        //TODO
        todo!() //TODO
    }
    sum_of_the_digits
}

// Auch hier die Tests bitte nicht anfassen.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_returns_sum_of_elements() {
        assert_eq!(test_sum(), 40);
    }

    #[test]
    fn test_sum_of_the_digits_zero() {
        assert_eq!(sum_of_the_digits(0), 0);
    }

    #[test]
    fn test_sum_of_the_digits_single_digit() {
        for n in 1..=9 {
            assert_eq!(sum_of_the_digits(n), n, "Quersumme von {n}");
        }
    }

    #[test]
    fn test_sum_of_the_digits_multiple_digits() {
        let cases = [
            (10, 1),
            (42, 6),
            (123, 6),
            (999, 27),
            (1_001, 2),
            (10_020, 3),
            (123_456_789, 45),
        ];

        for (n, expected) in cases {
            assert_eq!(sum_of_the_digits(n), expected, "Quersumme von {n}");
        }
    }

    #[test]
    fn test_sum_of_the_digits_powers_of_ten() {
        for exponent in 0..=8 {
            let n = 10_u32.pow(exponent);
            assert_eq!(sum_of_the_digits(n), 1, "Quersumme von {n}");
        }
    }
}
