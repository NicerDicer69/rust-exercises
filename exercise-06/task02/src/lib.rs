//! # Aufgabe 2
//!
//! ## Themen:
//! - Konstruktoren in Rust
//!
//! ## Ziel:
//! - Der Code kompiliert und alle Tests werden bestanden
//!
//! ## Wie überprüfe ich meinen Code:
//! ```sh
//! cargo check
//! cargo test
//! ```
//!
//! ## Hinweise
//! Rust kennt keine speziellen "Constructor"-Funktionen wie andere Sprachen.
//! Sie können innerhalb jeder Funktion Structs initialisieren:
//!
//! ```
//! #[derive(Debug, PartialEq)]
//! struct Wrapper { a: i32 }
//! fn create_wrapper() -> Wrapper {
//!     Wrapper { a: 0 }
//! }
//! assert_eq!(create_wrapper(),Wrapper { a: 0 });
//! ```
//!
//! Um den Code übersichtlicher zu gestalten, werden Funktionen, deren Zweck 
//! in erster Linie das Erzeugen von Structs ist, in den `impl`-Blocks des
//! Structs geschrieben.
//! Oft werden sie `new` genannt.
//! Der Aufruf erfolgt dann über den Namen des Struct-Typen, gefolgt von dem
//! Doppel-Doppelpunkt und dem Namen der Funktion.
//! (Es handelt sich damit um eine assoziierte Funktion)
//! ```
//! #[derive(Debug, PartialEq)]
//! struct Coin { value: i32 }
//! impl Coin {
//!     pub fn new(value: i32) -> Self {//Hier könnnte man statt "Self" auch "Coin" schreiben
//!         Coin { value }
//!     }
//! }
//! assert_eq!(Coin::new(4), Coin { value: 4 });
//! ```
//! In dieser Aufgabe sollen Sie verschiedene "Konstruktoren" schreiben, die
//! ein Struct je auf ihre Weise initialisieren.

/// Diese Konstante entspricht 90 Grad im Bogenmaß
use std::f64::consts::FRAC_PI_2;

/// Dieses Struct speichert ein Viereck mit allen seinen Winkeln und Längen
/// Alle Innenwinkel werden im Bogenmaß angegeben.
/// Seiten und Innenwinkel am Beispiel eines Rechtecks
///
/// ```text
///                c
///     +---------------------+
///     | delta         gamma |
///   d |                     | b
///     | alpha          beta |
///     +---------------------+
///                a
/// ```
struct Quadrilateral {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    alpha: f64,
    beta: f64,
    gamma: f64,
    delta: f64,
}

impl Quadrilateral {
    /// Initialisiert ein beliebiges Viereck.
    /// Für die Berechnung der fehlenden Maße können Sie `calculate_d_and_delta`
    /// verwenden.
    pub fn new(a: f64, b: f64, c: f64, alpha: f64, beta: f64, gamma: f64)
        -> Quadrilateral
    {
        todo!();
    }

    /// Berechnet `(d, delta)` für ein einfaches Viereck mit konsistenten Angaben.
    /// Alle Innenwinkel werden im Bogenmaß angegeben.
    /// (Funktion ist KI-generiert)
    fn calculate_d_and_delta(
        a: f64,
        b: f64,
        c: f64,
        alpha: f64,
        beta: f64,
        gamma: f64,
    ) -> (f64, f64) {
        use std::f64::consts::{PI, TAU};

        // Seite a verläuft vom Ursprung entlang der positiven x-Achse.
        let direction_b = PI - beta;
        let direction_c = direction_b + (PI - gamma);
        let x = a + b * direction_b.cos() + c * direction_c.cos();
        let y = b * direction_b.sin() + c * direction_c.sin();

        let d = x.hypot(y);
        let delta = TAU - alpha - beta - gamma;
        (d, delta)
    }

    /// Initialisiert ein Parallelogramm
    pub fn paralellogram(a: f64, b: f64, alpha: f64, beta: f64) -> Quadrilateral {
        todo!();
    }

    /// Initialisiert ein Rechteck
    /// Für rechte Winkel im Bogenmaß können Sie die Konstante `FRAC_PI_2` wie eine
    /// Variable nutzen
    pub fn rectangle(a: f64, b: f64) -> Quadrilateral {
        todo!();
    }

    /// Initialisiert ein Quadrat
    pub fn square(a: f64) -> Quadrilateral {
        todo!();
    }

}


#[cfg(test)]
mod tests {
    use super::Quadrilateral;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI};

    fn assert_dimensions(q: Quadrilateral, sides: [f64; 4], angles: [f64; 4]) {
        let [a, b, c, d] = sides;
        let [alpha, beta, gamma, delta] = angles;
        for (field, actual, expected) in [
            ("a", q.a, a),
            ("b", q.b, b),
            ("c", q.c, c),
            ("d", q.d, d),
            ("alpha", q.alpha, alpha),
            ("beta", q.beta, beta),
            ("gamma", q.gamma, gamma),
            ("delta", q.delta, delta),
        ] {
            assert!(
                (actual - expected).abs() < 1e-10,
                "{field}: erwartet {expected}, erhalten {actual}"
            );
        }
    }

    #[test]
    fn new_constructs_a_right_trapezoid() {
        // Eckpunkte ab alpha: (0, 0), (6, 0), (6, 3), (2, 3).
        let alpha = 3.0_f64.atan2(2.0);
        let q = Quadrilateral::new(6.0, 3.0, 4.0, alpha, FRAC_PI_2, FRAC_PI_2);

        assert_dimensions(
            q,
            [6.0, 3.0, 4.0, 13.0_f64.sqrt()],
            [alpha, FRAC_PI_2, FRAC_PI_2, PI - alpha],
        );
    }

    #[test]
    fn paralellogram_has_equal_opposite_sides_and_angles() {
        let alpha = FRAC_PI_3;
        let beta = 2.0 * FRAC_PI_3;
        let q = Quadrilateral::paralellogram(5.0, 3.0, alpha, beta);

        assert_dimensions(q, [5.0, 3.0, 5.0, 3.0], [alpha, beta, alpha, beta]);
    }

    #[test]
    fn rectangle_has_equal_opposite_sides_and_right_angles() {
        let q = Quadrilateral::rectangle(5.0, 3.0);

        assert_dimensions(q, [5.0, 3.0, 5.0, 3.0], [FRAC_PI_2; 4]);
    }

    #[test]
    fn square_has_equal_sides_and_right_angles() {
        let q = Quadrilateral::square(3.0);

        assert_dimensions(q, [3.0; 4], [FRAC_PI_2; 4]);
    }
}
