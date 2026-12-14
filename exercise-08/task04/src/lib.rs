//! # Aufgabe 04
//!
//! ## Thema
//! - Option und Result
//! - Der `?`-Operator
//! - Pattern matching mit `match` (Wiederholung)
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
//! ## Hinweise
//! Der `?`-Operator ist ein hilfreiches Werkzeug, der oft dafür genutzt werden kann, Quelltext
//! kompakt zu gestalten.
//! Wichtig ist, dass Sie ihn inmitten einer Zeile (mehrfach) verwenden können.
//! ```
//! # fn main() -> Result<(),()> {
//! let a: Result<(),Result<&str,()>> = Err(Ok("Hi"));
//! let b = a.err().ok_or(())?.map(str::to_lowercase)?;
//! assert_eq!(b, String::from("hi"));
//! # Ok(())
//! # }
//! ```
//! Schauen wir uns noch einmal an, was in der Zeile passiert, in der `b` zugewiesen wird.
//! Wir gehen von links nach rechts durch:
//! - `a` hat den Typ `Result<(),Result<&str,()>>` und den Wert `Err(Ok("Hi"))`
//! - `.err()` wandelt das in eine `Option<Result<&str,()>> mit dem Wert `Some(Ok("Hi"))` um
//! - `.ok_or(())` wandelt das wiederum in ein `Result<Result<&str,()>,()>` mit dem Wert
//!     `Ok(Ok("Hi"))` um (Die beiden Varianten-Typen des äußeren Results sind im Vergleich zum Typ
//!     von `a` vertauscht)
//! - `?` wandelt das wiederum in ein Result<&str,()> um, ein eventueller `Err(())` wäre `return`ed
//!     worden, der Wert ist nun `Ok("Hi")`
//! - `.map(str::to_lowercase)` wandelt das wiederum in ein `Result<String,()>` mit dem Wert
//!     `Ok(String::from("hi"))` um (Die genauen Details werden wir später noch mal beleuchten)
//! - das zweite `?` wandelt das dann in einen `String` mit dem Wert `String::from("hi")`, ein
//!     eventueller `Err(())` wäre `return`ed worden
//!
//! Wenn Sie dieses Beispiel verstanden haben, sind Sie bereit für die Übungsaufgabe!
//! Wir nehmen wieder das Beispiel der Produktion eines Nietes, verändern aber die Prozesse mithilfe
//! des `?`-Operators etwas.

/// Unser Rohling. Alle Einheiten sind fiktiv.
#[derive(Debug)]
pub struct Slug {
    // Zähigkeit, also die allgemeine Resistenz gegenüber mechanischer Spannung
    toughness: i32,
    // Duktilität, also die Dehnbarkeit unter Spannung
    ductility: i32,
    // Volumen
    volume: u32,
} 

/// Da die Daten gleich bleiben, wrappen wir unseren Rohling, um einen Niet zu bekommen
#[derive(Debug)]
pub struct Rivet(Slug);

/// Bei einem fehlerhaften Niet interessieren uns nicht so sehr die phyischen Eigenschaften, sondern
/// der Ausschlussgrund, weswegen wir ihn als Enum modellieren
#[derive(Debug)]
pub enum FaultyRivet {
    TooSmall,
    TooBig,
    Malformed,
}

/// Wir definieren einen allgemeinen Fehlertyp, der sich mit dem `?`-Operator leichter zurückgeben
/// lässt
pub enum RivetError {
    TooSmallSlug,
    Destroyed,
    Faulty(FaultyRivet),
}


#[allow(unused)]
impl Slug {
    /// Implementieren Sie diese Funktion so, dass sie den `TooSmallSlug`-Fehler zurückgibt, wenn das
    /// Volumen des Rohlings kleiner als 50 ist, diesmal mit `match` und einem anderen Fehlertyp.
    fn test_size(self) -> Result<Self, RivetError> { 
        match todo!() {
            _ => todo!() // Sie können diese Zeile komplett ersetzen
        }
    } 

    /// Implementieren Sie diese Funktion so, dass sie einen `RivetError` mit dem Wert
    /// `FaultyRivet::Malformed` zurückgibt, wenn die Duktilität kleiner als 10 ist, diesmal
    /// mit `match` und einem anderen Fehlertyp
    fn transform(self) -> Result<Rivet, RivetError> {
        match todo!() {
            _ => todo!() // Sie können diese Zeile komplett ersetzen
        }
    }

    /// Anstelle hier zu filtern und zu ersetzen, geben wir den Fehler weiter:
    /// Implementieren Sie die Funktion `process`, die aus einem Rohling eine Niete oder ein
    /// entsprechendes `Err` macht.
    /// Nutzen Sie den `?`-Operator um zu kleine Rohlinge sofort zurückzugeben.
    /// Ihre Implementation sollte auf eine Zeile passen.
    pub fn process(self) -> Result<Rivet, RivetError> {
        todo!()
    }
} 


#[allow(unused)]
impl Rivet {

    /// Implementieren Sie diese Funktion diesmal so, dass sie statt `None`
    /// `Err(FaultyRivet::Destroyed) zurückgibt, wenn die `toughness`
    /// des Rohlings in ihrem Niet kleiner als -10 ist.
    fn test_toughness(self) -> Result<Self, RivetError> {
        todo!()
    }

    /// Implementieren Sie diese Funktion diesmal so, dass Sie
    /// - `Err(RivetError::Faulty(FaultyRivet::TooSmall))` zurückgibt, wenn das Volumen des
    ///     Rohlings kleiner als 60 ist
    /// - `Ok(self)` zurückgibt, wenn das Volumen des Rohlings größer gleich 60 und kleiner als 80
    /// ist.
    /// - `Err(RivetError::Faulty(FaultyRivet::TooBig))` zurückgibt, wenn das Volumen des
    ///     Rohlings größer gleich 80 ist
    fn test_size(self) -> Result<Self, RivetError> {
        todo!()
    }

    /// Implementieren Sie diese Funktion so, dass sie zuerst die Zähigkeit und dann die
    /// Größe testet und zurückgibt:
    /// - `Ok(Ok(self))`, wenn beide Tests erfolgreich sind.
    /// - `Err(e)`, wenn der Zähigkeitstest mit dem Fehler `e` scheitert
    /// - `Ok(Err(e))`, wenn der Größentest mit dem Fehler `e` scheitert
    /// Sie benötigen keine Methoden aus der Standardbibliothek.
    fn test(self) -> Result<Result<Self, RivetError>, RivetError> {
        match self.test_toughness() {
            _ => todo!() // Sie können diese Zeile komplett ersetzen
        } 
    } 

    /// Implementieren Sie diese Funktion so, dass sie aus einem Rohling einen Niet macht und ihn
    /// testet.
    /// Nutzen Sie den `?`-Operator zweimal.
    /// Ihre Implementation sollte auf eine Zeile passen.
    pub fn process(slug: Slug) -> Result<Self, RivetError> {
        todo!()
    }

    /// Implementieren Sie die Funktion `process` noch einmal, ersetzen Sie diesmal aber einen
    /// `?`-Operator durch die Methode `flatten` aus der Standardbibliothek:
    /// https://doc.rust-lang.org/stable/std/result/enum.Result.html#method.flatten
    /// Ihre Implementation sollte immer noch auf eine Zeile passen.
    pub fn process_alt(slug: Slug) -> Result<Self, RivetError> {
        todo!()
    }

    /// Hilfsfunktion, erzeugt ein Replacement:
    pub fn generate_replacement() -> Self {
        Self(Slug {
            toughness: 20,
            ductility: 20,
            volume: 70,
        })
    }
}


/// Implementieren Sie diese Funktion so, dass Sie in Fällen von `RivetError::SlugTooSmall`
/// und `RivetError::Destroyed` den `Err` durch ein `Ok` mit dem Replacement ersetzt.
/// `Ok` und `Err(RivetError::Faulty)` sollen so, wie sie sind, wieder zurückgegeben werden.
#[allow(unused)]
pub fn replace_missing(input: Result<Rivet, RivetError>) -> Result<Rivet, RivetError> {
    match  input {
        _ => todo!() // Sie können diese Zeile komplett ersetzen
    }
}

#[cfg(test)]
mod tests {
    use super::{replace_missing, FaultyRivet, Rivet, RivetError, Slug};

    fn slug(toughness: i32, ductility: i32, volume: u32) -> Slug {
        Slug {
            toughness,
            ductility,
            volume,
        }
    }

    fn assert_slug(actual: Slug, expected: Slug, context: &str) {
        assert_eq!(
            (actual.toughness, actual.ductility, actual.volume),
            (expected.toughness, expected.ductility, expected.volume),
            "{context} (Zähigkeit, Duktilität, Volumen)"
        );
    }

    fn assert_rivet(result: Result<Rivet, RivetError>, expected: Slug, context: &str) {
        let Ok(Rivet(actual)) = result else {
            panic!("{context}: Ok(niet) erwartet");
        };
        assert_slug(actual, expected, context);
    }

    #[test]
    fn slug_test_size() {
        assert!(
            matches!(slug(17, 13, 49).test_size(), Err(RivetError::TooSmallSlug)),
            "Bei Volumen 49 wird TooSmallSlug erwartet"
        );
        let Ok(actual) = slug(17, 13, 50).test_size() else {
            panic!("Bei Volumen 50 wird Ok(rohling) erwartet");
        };
        assert_slug(actual, slug(17, 13, 50), "Rohling bei Volumen 50");
    }

    #[test]
    fn slug_transform() {
        assert!(
            matches!(
                slug(17, 9, 70).transform(),
                Err(RivetError::Faulty(FaultyRivet::Malformed))
            ),
            "Bei Duktilität 9 wird Faulty(Malformed) erwartet"
        );
        assert_rivet(
            slug(17, 10, 70).transform(),
            slug(17, 10, 70),
            "Niet bei Duktilität 10",
        );
    }

    #[test]
    fn slug_process() {
        assert!(
            matches!(slug(17, 9, 49).process(), Err(RivetError::TooSmallSlug)),
            "Bei Volumen 49 und Duktilität 9 wird zuerst TooSmallSlug erwartet"
        );
        assert!(
            matches!(
                slug(17, 9, 50).process(),
                Err(RivetError::Faulty(FaultyRivet::Malformed))
            ),
            "Bei Volumen 50 und Duktilität 9 wird Faulty(Malformed) erwartet"
        );
        assert_rivet(
            slug(-11, 10, 50).process(),
            slug(-11, 10, 50),
            "Niet nach der Verarbeitung des Rohlings",
        );
    }

    #[test]
    fn rivet_test_toughness() {
        assert!(
            matches!(
                Rivet(slug(-11, 13, 70)).test_toughness(),
                Err(RivetError::Destroyed)
            ),
            "Bei Zähigkeit -11 wird Destroyed erwartet"
        );
        assert_rivet(
            Rivet(slug(-10, 13, 70)).test_toughness(),
            slug(-10, 13, 70),
            "Niet bei Zähigkeit -10",
        );
    }

    #[test]
    fn rivet_test_size() {
        assert!(
            matches!(
                Rivet(slug(17, 13, 59)).test_size(),
                Err(RivetError::Faulty(FaultyRivet::TooSmall))
            ),
            "Bei Volumen 59 wird Faulty(TooSmall) erwartet"
        );
        for volume in [60, 79] {
            assert_rivet(
                Rivet(slug(17, 13, volume)).test_size(),
                slug(17, 13, volume),
                &format!("Niet bei Volumen {volume}"),
            );
        }
        assert!(
            matches!(
                Rivet(slug(17, 13, 80)).test_size(),
                Err(RivetError::Faulty(FaultyRivet::TooBig))
            ),
            "Bei Volumen 80 wird Faulty(TooBig) erwartet"
        );
    }

    #[test]
    fn rivet_test() {
        assert!(
            matches!(
                Rivet(slug(-11, 13, 59)).test(),
                Err(RivetError::Destroyed)
            ),
            "Bei Zähigkeit -11 und Volumen 59 wird zuerst Err(Destroyed) erwartet"
        );
        assert!(
            matches!(
                Rivet(slug(-10, 13, 59)).test(),
                Ok(Err(RivetError::Faulty(FaultyRivet::TooSmall)))
            ),
            "Bei Volumen 59 wird Ok(Err(Faulty(TooSmall))) erwartet"
        );
        assert!(
            matches!(
                Rivet(slug(-10, 13, 80)).test(),
                Ok(Err(RivetError::Faulty(FaultyRivet::TooBig)))
            ),
            "Bei Volumen 80 wird Ok(Err(Faulty(TooBig))) erwartet"
        );
        let Ok(result) = Rivet(slug(-10, 13, 60)).test() else {
            panic!("Bei Zähigkeit -10 und Volumen 60 wird Ok(Ok(niet)) erwartet");
        };
        assert_rivet(result, slug(-10, 13, 60), "Niet nach beiden Prüfungen");
    }

    fn assert_rivet_process(process: fn(Slug) -> Result<Rivet, RivetError>) {
        assert!(
            matches!(process(slug(-11, 9, 49)), Err(RivetError::TooSmallSlug)),
            "Bei Volumen 49 wird zuerst TooSmallSlug erwartet"
        );
        assert!(
            matches!(
                process(slug(-11, 9, 60)),
                Err(RivetError::Faulty(FaultyRivet::Malformed))
            ),
            "Bei Duktilität 9 und Zähigkeit -11 wird zuerst Faulty(Malformed) erwartet"
        );
        assert!(
            matches!(process(slug(-11, 10, 59)), Err(RivetError::Destroyed)),
            "Bei Zähigkeit -11 und Volumen 59 wird zuerst Destroyed erwartet"
        );
        assert!(
            matches!(
                process(slug(-10, 10, 59)),
                Err(RivetError::Faulty(FaultyRivet::TooSmall))
            ),
            "Bei Volumen 59 wird Faulty(TooSmall) erwartet"
        );
        assert!(
            matches!(
                process(slug(-10, 10, 80)),
                Err(RivetError::Faulty(FaultyRivet::TooBig))
            ),
            "Bei Volumen 80 wird Faulty(TooBig) erwartet"
        );
        assert_rivet(
            process(slug(-10, 10, 60)),
            slug(-10, 10, 60),
            "Niet nach der vollständigen Verarbeitung",
        );
    }

    #[test]
    fn rivet_process() {
        assert_rivet_process(Rivet::process);
    }

    #[test]
    fn rivet_process_alt() {
        assert_rivet_process(Rivet::process_alt);
    }

    #[test]
    fn replace_missing_replaces_missing_rivets() {
        for (error, name) in [
            (RivetError::TooSmallSlug, "TooSmallSlug"),
            (RivetError::Destroyed, "Destroyed"),
        ] {
            assert_rivet(
                replace_missing(Err(error)),
                Rivet::generate_replacement().0,
                &format!("Ersatzniet für {name}"),
            );
        }
    }

    #[test]
    fn replace_missing_preserves_other_results() {
        assert_rivet(
            replace_missing(Ok(Rivet(slug(-11, 9, 80)))),
            slug(-11, 9, 80),
            "Ursprünglicher Niet aus Ok",
        );
        for fault in [
            FaultyRivet::TooSmall,
            FaultyRivet::TooBig,
            FaultyRivet::Malformed,
        ] {
            let name = format!("{fault:?}");
            let expected = std::mem::discriminant(&fault);
            let result = replace_missing(Err(RivetError::Faulty(fault)));
            let Err(RivetError::Faulty(actual)) = result else {
                panic!("Err(Faulty({name})) erwartet");
            };
            assert_eq!(
                std::mem::discriminant(&actual),
                expected,
                "Unveränderter Fehler {name} erwartet, {actual:?} erhalten"
            );
        }
    }
}
