//! # Aufgabe 03
//!
//! ## Thema
//! - Option und Result
//! - Funktionen der Standardbibliothek für Option und Result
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
//! `Option` und `Result` sind zwar in der Standardbibliothek definiert, sie sind aber keine speziellen
//! Typen, sondern einfach nur normale Enums.
//! Alles, was Sie mit Enums machen können, können Sie auch mit `Option` und `Result` entsprechend tun.
//! Eine Besonderheit gibt es aber: Bei `Option` und `Result` können Sie den `?`-Operator nutzen,
//! das geht bei anderen Enums nicht.
//!
//! Viele Aktionen mit `Option` und `Result` werden sehr häufig in verschiedenen Programmen
//! gebraucht und sind deshalb als Methoden der jeweiligen Enums in der Standardbibliothek
//! definiert.
//! In dieser Aufgabe sollen einige Methoden aus der Standardbibliothek angewendet werden.
//! Zur Verdeutlichung modellieren wir einen Industrieprozess, in dem ein Metallrohling zu einem
//! Niet (oder einer Niete) verarbeitet wird.
//! Die Daten, die im Rohling gespeichert sind, bestimmen, ob am Ende ein Niet herauskommt, in der
//! Praxis sieht man das einem Rohling natürlich nicht von außen an.
//! Unser Industrieprozess funktioniert so ähnlich, wie das Input in einem Programm: Nutzer können
//! fehlerhafte Daten eingeben, eine Festplatte kann einen Lesefehler haben oder die Eingabe hat die
//! falsche Kodierung.
//! Diese Übung ist nicht unbedingt ein Beispiel für guten Programmierstil, es geht eher darum, dass
//! Sie lernen, bestimmte Methoden und Syntax-Varianten zu nutzen.

use crate::FaultyRivet::Malformed;

/// Unser Rohling. Alle Einheiten sind fiktiv.
#[derive(Debug)]
struct Slug {
    // Zähigkeit, also die allgemeine Resistenz gegenüber mechanischer Spannung
    toughness: i32,
    // Duktilität, also die Dehnbarkeit unter Spannung
    ductility: i32,
    // Volumen
    volume: u32,
} 

/// Da die Daten gleich bleiben, wrappen wir unseren Rohling, um einen Niet zu bekommen
#[derive(Debug)]
struct Rivet(Slug);

/// Um die Aufgabe etwas schwerer zu machen, modellieren wir einen zu kleinen Rohling separat
#[derive(Debug)]
struct TooSmallSlug;

/// Bei einem fehlerhaften Niet interessieren uns nicht so sehr die phyischen Eigenschaften, sondern
/// der Ausschlussgrund, weswegen wir ihn als Enum modellieren
#[derive(Debug)]
enum FaultyRivet {
    TooSmall,
    TooBig,
    Malformed,
}


#[allow(unused)]
impl Slug {
    /// Implementieren Sie diese Funktion so, dass sie einen Result-Fehler zurückgibt, wenn das
    /// Volumen des Rohlings kleiner als 50 ist.
    /// Diese Funktion dient als Beispiel dafür, wie die Result-Varianten initialisiert werden,
    /// lassen Sie sich bei den anderen Aufgaben davon inspirieren.
    fn test_size(self) -> Result<Self, TooSmallSlug> { 
        if self.volume < 50{
            Err(TooSmallSlug)
        } else {
            Ok(self)
        }
    }

    /// Implementieren Sie diese Funktion so, dass sie einen Result-Fehler mit dem Wert
    /// `FaultyRivet::Malformed` zurückgibt, wenn die Duktilität kleiner als 10 ist.
    fn transform(self) -> Result<Rivet, FaultyRivet> {
        if self.ductility < 10 {
            Err(FaultyRivet::Malformed)
        } else {
            // So erzeugt man eine Enum-Variante (Tuple-Struct) mit einem anderen Tulpe-Struct darin
            // Alles kein Hexenwerk...
            Ok(Rivet(self))
        }
    }

    /// Implementieren Sie diese Funktion so, dass sie aus bei `Err`-Varianten von `input`
    /// None zurückgibt, bei `Ok`-Varianten `Some` (mit dem Wert aus dem `Ok`).
    /// Nutzen Sie die Methode `ok` aus der Standardbibliothek:
    /// https://doc.rust-lang.org/stable/std/result/enum.Result.html#method.ok
    /// Ihre Implementation sollte auf eine Zeile passen!
    fn filter_out_small(input: Result<Self, TooSmallSlug>) -> Option<Self> {
       input.ok()
    }

    /// Implementieren Sie diese Funktion so, dass Sie bei `None`-Varianten das `replacement`
    /// zurückgibt, bei `Some`-Varianten den darin enthaltenen Wert.
    /// Nutzen Sie die Methode `unwrap_or` aus der Standardbibliothek:
    /// https://doc.rust-lang.org/std/option/enum.Option.html#method.unwrap_or
    /// Ihr Ersatz für das todo sollte auf eine Zeile passen!
    fn replace_filtered_out(input: Option<Self>) -> Self {
        let replacement = Slug {
            toughness: 20,
            ductility: 20,
            volume: 70,
        };
        todo!()
    }

    /// Versuchen Sie zu verstehen, was hier passiert (das ist nicht unbedingt guter
    /// Programmierstil, es geht ums Prinzip)
    pub fn process(self) -> Result<Rivet, FaultyRivet> {
        Self::replace_filtered_out(Self::filter_out_small(self.test_size())).transform()
    }
}

#[allow(unused)]
impl Rivet {

    /// Implementieren Sie diese Funktion so, dass sie `None` zurückgibt, wenn die `toughness`
    /// des Rohlings in ihrem Niet kleiner als -10 ist.
    /// Zur Erinnerung: Auf die Felder eines Tuple-Structs greifen Sie genau so zu, wie auf die
    /// Felder eines Tuples
    fn test_toughness(self) -> Option<Self> {
        todo!()
    }

    /// Implementieren Sie diese Funktion so, dass Sie
    /// - `Err(FaultyRivet::TooSmall)` zurückgibt, wenn das Volumen des Rohlings kleiner als 60 ist
    /// - `Ok(self)` zurückgibt, wenn das Volumen des Rohlings größer gleich 60 und kleiner als 80
    /// ist.
    /// - `Err(FaultyRivet::TooBig)` zurückgibt, wenn das Volumen des Rohlings größer gleich 80 ist
    /// Nutzen Sie Ranges als Pattern!
    fn test_size(self) -> Result<Self, FaultyRivet> {
        match self.0.volume {
            _ => todo!() // Sie können diese Zeile komplett ersetzen
        }
    }

    /// Implementieren Sie diese Funktion so, dass Sie das Ergebnis von `test_toughness`
    /// zurückgibt, wenn `input` `Ok` ist und `None`, wenn `input` `Err` ist.
    fn test_prod_result_for_toughness(input: Result<Self, FaultyRivet>) -> Option<Self> {
        match input.ok() {
            _ => todo!() // Sie können diese Zeile komplett ersetzen
        } 
    }

    /// Implementieren Sie diese Funktion so, dass sie 
    /// - `Ok(None)` zurückgibt, wenn `input` `None` ist,
    /// - `Ok(Some(x))` zurückgibt, wenn `input` `Some(rivet)` ist und `rivet.test_size()` `Ok(x)`
    /// zurückgibt 
    /// - `Err(y)` zurückgibt, wenn `input` `Some(rivet)` ist und `rivet.test_size()` `Err(y)`
    /// zurückgibt
    /// Nutzen Sie die Methode `transpose` aus der Standardbibliothek:
    /// https://doc.rust-lang.org/std/option/enum.Option.html#method.transpose
    /// Wenn Sie das tun, müssen Sie in ihrem Code `x` und `y` auch nicht als Variablen deklarieren.
    /// Diese Aufgabe ist etwas schwieriger, wenn Sie nicht weiterwissen, ist es nicht so schlimm,
    /// wenn Sie in die Lösung schauen und versuchen, sie zu verstehen.
    fn test_option_for_size(input: Option<Self>) -> Result<Option<Self>,FaultyRivet>{
        match input {
            Some(rivet) => todo!(),
            None => todo!(),
        }
    }

    /// Implementieren Sie diese Funktion so, dass Sie
    /// - `Some(x)` zurückgibt, wenn `input` `Ok(Some(x))` ist
    /// - ansonsten `None` zurückgibt.
    /// (also die fehlerhaften Nieten aussortiert)
    /// Nutzen Sie die Methoden `ok` und `flatten` aus der Standardbibliothek:
    /// https://doc.rust-lang.org/stable/std/result/enum.Result.html#method.ok
    /// https://doc.rust-lang.org/std/option/enum.Option.html#method.flatten
    /// Ihre Implementation sollte auf eine Zeile passen!
    /// Auch diese Aufgabe ist auf den ersten Blick etwas schwieriger, die Lösung
    /// kann aber sehr elegant und einfach aussehend sein!
    fn filter_out_faulty(input: Result<Option<Self>, FaultyRivet>) -> Option<Self> {
        todo!()
    }
    
    /// Versuchen Sie zu verstehen, was hier passiert (das ist nicht unbedingt guter
    /// Programmierstil, es geht ums Prinzip)
    pub fn process(input: Result<Self, FaultyRivet>) -> Option<Self> {
        Self::filter_out_faulty(
            Self::test_option_for_size(
                Self::test_prod_result_for_toughness(input)))
    }
        
}

#[cfg(test)]
mod tests {
    use super::{FaultyRivet, Rivet, Slug, TooSmallSlug};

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

    #[test]
    fn slug_test_size() {
        let result = slug(17, 13, 49).test_size();
        assert!(
            matches!(result, Err(TooSmallSlug)),
            "Bei Volumen 49 wird Err(TooSmallSlug) erwartet, erhalten: {result:?}"
        );

        let actual = slug(17, 13, 50)
            .test_size()
            .expect("Bei Volumen 50 wird Ok mit dem ursprünglichen Rohling erwartet");
        assert_slug(actual, slug(17, 13, 50), "Rohling bei Volumen 50");
    }

    #[test]
    fn slug_transform() {
        let result = slug(17, 9, 70).transform();
        assert!(
            matches!(result, Err(FaultyRivet::Malformed)),
            "Bei Duktilität 9 wird Err(Malformed) erwartet, erhalten: {result:?}"
        );

        let Rivet(actual) = slug(17, 10, 70)
            .transform()
            .expect("Bei Duktilität 10 wird Ok mit einem Niet erwartet");
        assert_slug(actual, slug(17, 10, 70), "Rohling im Niet");
    }

    #[test]
    fn slug_filter_out_small() {
        let result = Slug::filter_out_small(Err(TooSmallSlug));
        assert!(
            result.is_none(),
            "Für Err(TooSmallSlug) wird None erwartet, erhalten: {result:?}"
        );

        let actual = Slug::filter_out_small(Ok(slug(17, 13, 49)))
            .expect("Für Ok(rohling) wird Some(rohling) erwartet, auch bei Volumen 49");
        assert_slug(actual, slug(17, 13, 49), "Rohling aus Ok");
    }

    #[test]
    fn slug_replace_filtered_out() {
        let actual = Slug::replace_filtered_out(None);
        assert_slug(actual, slug(20, 20, 70), "Ersatzrohling für None");

        let actual = Slug::replace_filtered_out(Some(slug(17, 13, 49)));
        assert_slug(actual, slug(17, 13, 49), "Rohling aus Some");
    }

    #[test]
    fn rivet_test_toughness() {
        let result = Rivet(slug(-11, 13, 70)).test_toughness();
        assert!(
            result.is_none(),
            "Bei Zähigkeit -11 wird None erwartet, erhalten: {result:?}"
        );

        let Rivet(actual) = Rivet(slug(-10, 13, 70))
            .test_toughness()
            .expect("Bei Zähigkeit -10 wird Some mit dem ursprünglichen Niet erwartet");
        assert_slug(actual, slug(-10, 13, 70), "Rohling im Niet bei Zähigkeit -10");
    }

    #[test]
    fn rivet_test_size() {
        let result = Rivet(slug(17, 13, 59)).test_size();
        assert!(
            matches!(result, Err(FaultyRivet::TooSmall)),
            "Bei Volumen 59 wird Err(TooSmall) erwartet, erhalten: {result:?}"
        );

        for volume in [60, 79] {
            let result = Rivet(slug(17, 13, volume)).test_size();
            let Ok(Rivet(actual)) = result else {
                panic!("Bei Volumen {volume} wird Ok mit dem Niet erwartet, erhalten: {result:?}");
            };
            assert_slug(actual, slug(17, 13, volume), &format!("Niet bei Volumen {volume}"));
        }

        let result = Rivet(slug(17, 13, 80)).test_size();
        assert!(
            matches!(result, Err(FaultyRivet::TooBig)),
            "Bei Volumen 80 wird Err(TooBig) erwartet, erhalten: {result:?}"
        );
    }

    #[test]
    fn rivet_test_prod_result_for_toughness() {
        let result = Rivet::test_prod_result_for_toughness(Err(FaultyRivet::Malformed));
        assert!(
            result.is_none(),
            "Für Err(Malformed) wird None erwartet, erhalten: {result:?}"
        );

        let result = Rivet::test_prod_result_for_toughness(Ok(Rivet(slug(-11, 13, 70))));
        assert!(
            result.is_none(),
            "Für Ok mit Zähigkeit -11 wird None erwartet, erhalten: {result:?}"
        );

        let Rivet(actual) = Rivet::test_prod_result_for_toughness(Ok(Rivet(slug(-10, 13, 70))))
            .expect("Für Ok mit Zähigkeit -10 wird Some mit dem ursprünglichen Niet erwartet");
        assert_slug(actual, slug(-10, 13, 70), "Niet aus Ok bei Zähigkeit -10");
    }

    #[test]
    fn rivet_test_option_for_size() {
        let result = Rivet::test_option_for_size(None);
        assert!(
            matches!(result, Ok(None)),
            "Für None wird Ok(None) erwartet, erhalten: {result:?}"
        );

        let result = Rivet::test_option_for_size(Some(Rivet(slug(17, 13, 60))));
        let Ok(Some(Rivet(actual))) = result else {
            panic!("Für Some mit Volumen 60 wird Ok(Some(niet)) erwartet, erhalten: {result:?}");
        };
        assert_slug(actual, slug(17, 13, 60), "Niet aus Some bei Volumen 60");

        let result = Rivet::test_option_for_size(Some(Rivet(slug(17, 13, 59))));
        assert!(
            matches!(result, Err(FaultyRivet::TooSmall)),
            "Für Some mit Volumen 59 wird Err(TooSmall) erwartet, erhalten: {result:?}"
        );

        let result = Rivet::test_option_for_size(Some(Rivet(slug(17, 13, 80))));
        assert!(
            matches!(result, Err(FaultyRivet::TooBig)),
            "Für Some mit Volumen 80 wird Err(TooBig) erwartet, erhalten: {result:?}"
        );
    }

    #[test]
    fn rivet_filter_out_faulty() {
        let actual = Rivet::filter_out_faulty(Ok(Some(Rivet(slug(-11, 13, 80)))))
            .expect("Für Ok(Some(niet)) wird Some(niet) erwartet, unabhängig von seinen Werten");
        assert_slug(actual.0, slug(-11, 13, 80), "Niet aus Ok(Some(niet))");

        let result = Rivet::filter_out_faulty(Ok(None));
        assert!(
            result.is_none(),
            "Für Ok(None) wird None erwartet, erhalten: {result:?}"
        );

        let result = Rivet::filter_out_faulty(Err(FaultyRivet::TooBig));
        assert!(
            result.is_none(),
            "Für Err(TooBig) wird None erwartet, erhalten: {result:?}"
        );
    }
}
