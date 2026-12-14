//! # Aufgabe 05
//!
//! ## Ziel
//! - Das Programm kompiliert nach jeder Ausbaustufe fehlerfrei
//! - Die Umrechnung(en) werden korrekt ausgeführt
//!
//! ## Themen
//! - Einlesen von Werten von der Kommandozeile
//! - Parsing und Type-Casts
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//!
//! ## Teilaufgaben
//!
//! 1) Wir beginnen mit der einfachen Konvertierung von Celsius nach Fahrenheit.
//! Lesen Sie einen Wert über `stdin` ein, berechnen Sie das Ergebnis und geben Sie es aus.
//!
//! 2) Erweitern Sie Ihr Programm um eine Endlosschleife (`loop`), um beliebig viele Werte einlesen und
//! konvertieren zu können. Um das Programm abzubrechen, nutzen Sie die Tastenkombination `Ctrl+C`.
//!
//! 3) Ersetzen Sie die "Abbruchbedingung" durch eine Überprüfung der Eingabe vor der Berechnung.
//! - Wenn der Buchstabe "q" eingegeben wird, soll die `loop` abgebrochen werden und sich das Programm beenden.
//!
//! 4) Erweitern Sie Ihre Schleife um eine weitere Entscheidung, welche Konvertierung ausgeführt werden soll.
//! Dazu sind weitere Eingabeparameter und Entscheidungen nötig.
//! - Celsius -> Fahrenheit
//! - Fahrenheit -> Celsius
//!
//! 5) Führen Sie die dritte Einheit "Kelvin" ein und erweitern Sie Ihr Programm so, dass zwischen allen drei
//! Einheiten hin und her konvertiert werden kann.
//! Insgesamt sollten Sie am Ende sieben (inkl. Abbruch) unterschiedliche Parameter haben.
//!
//! ## Hinweise
//! Arbeiten Sie die Teilaufgaben schrittweise ab und testen Sie jeweils das Ergebnis.
//!
//! Korrekte Formeln für die Umrechnung zwischen Temperatur-Einheiten finden Sie hier:
//! -> https://www.metric-conversions.org/temperature/celsius-to-fahrenheit.htm
//!
//! Zum Einlesen und Konvertieren von Werten nutzen Sie die Rust-STD:
//! -> https://doc.rust-lang.org/std/primitive.str.html#method.parse
//!
//! Um den eingelesenen `String` (Datentyp) zu säubern, also überflüssige Zeichen am Ende zu entfernen,
//! nutzen Sie die Methode `trim()`.
//! Sie werden hier einige neue Dinge sehen, bspw. `parse::<TYPE>()` oder `unwrap()`.
//! Wir werden in einer späteren Übung genauer auf diese Themen eingehen.

// We need to include a library here
use std::io;

fn main() {
    // Variable for handling input read from stdin
    let mut buffer = String::new();

    // Your implementation
    todo!();
}
