//! # Aufgabe 01
//!
//! ## Thema
//! - Eigene Datentypen erweitern, Alternativen abbilden
//! - Arbeiten mit Datenimport, "serde"
//!
//! ## Ziel
//! - Der Code kompiliert, alle Ausgaben sind korrekt und erwartbar
//! - Verständnis für das Arbeiten mit enums, json erweitern
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//!
//! ## Vorinformationen
//! Wenn wir über das Parsen von Dateien in Rust sprechen, führt kein Weg an `serde` (SERializing und DEserializing) vorbei.
//! Dieses Framework bietet eine Menge Parser für unterschiedliche Textformate an, bspw. XML, YAML, JSON und mehr.
//! Für diese und folgende Aufgaben nutzen wir das Crate `serde_json` (bereits vorkonfiguriert).
//! Dokumentation: https://serde.rs/
//!
//! Wichtig zu wissen ist, dass unsere eigenen Datentypen (Struct, Enum) Funktionalität von `serde` implementieren müssen,
//! oder besser ableiten via `derive`. Den Anfang machen wir mit `Deserialize` zum Einlesen von Text in unsere Datentypen.
//! Wollen wir unsere Datentypen in eine Textdatei schreiben, müssen wir zusätzlich noch `Serialize` hinzufügen.
//!
//! Neben dem bekannten `derive` bringt `serde` noch eigene Makros und Annotationen mit (siehe Doku).
//! Sehr häufig nutzen wir bspw. `camelCase`:
//! ```rust
//! #[serde(rename_all = "camelCase")]
//! struct Book {
//!   // ...
//! }
//! ```
//!
//! ## Teilaufgaben
//!
//! ### 1) Datenformat analysieren und in Code abbilden
//! Analysieren Sie die gegebene Bibliotheksdatei "library.json".
//! - Erweitern Sie Ihre Implementierung aus Übung E06-T03 um die neuen Medientypen
//! - Nutzen Sie ein `enum`, um alle Möglichkeiten neben `Book` abzubilden
//!
//! ### 2) Arbeiten mit `serde`
//! Mit dieser Teilaufgabe steigen wir in die Tiefen des Parsen und Verarbeitens von Textdateien ein und
//! nutzen dazu das externe Crate `serde` (ist bereits mit Cargo hinzugefügt und konfiguriert).
//!
//! - Lesen Sie sich in die grundlegende Arbeitsweise mit dem Paket `serde` ein
//! - Fügen Sie Ihren Structs und Enums entsprechende Annotationen hinzu (weitere `derive`)
//!   - Als Hilfestellung siehe die Beispiele hier: https://serde.rs/examples.html
//! - Implementieren Sie die Funktion `read_library_file()`, welche die Datei `library.json` korrekt
//!   in Ihre existierenden Datentypen einliest
//!   - Datei öffnen und mit einem Buffer arbeiten: https://doc.rust-lang.org/std/fs/struct.File.html
//!   - Funktion `from_reader` hilft hier weiter (`serde_json`): https://docs.rs/serde_json/latest/serde_json/fn.from_reader.html
//! - Geben Sie am Ende die Bibliothek aus (pretty-print)
//!
//! ### 3) Erweitern der Implementierung
//! - Implementieren Sie Funktionen/Methoden zum Hinzufügen neuer Items (`Book`, `Newspaper`, `Movie`)
//!   - Sie können die Lösung vom letzten Mal wiederverwenden und erweitern
//! - EXTRA: Recherchieren Sie die Basics zum CRUD-Pattern.
//!   Was muss für Ihre Datentypen alles implementiert werden, damit es erfüllt ist?
//!   - CRUD: Create | Read | Update | Delete
//!
//! ### 4) Speichern der internen Bibliothek in einer Datei
//! Implementieren Sie die Funktion `write_library_file()` und schreiben Sie Ihre aktualisierte Bibliothek
//! zurück in die Datei `library.json`.
//! Rufen Sie die Funktion vor Beenden des Programms auf.
//!
//! - Hinweis: Neben `Deserialize` wird nun auch `Serialize` im `derive` benötigt
//!   - Siehe auch hierzu die Dokumentation von `serde`

use serde_json::Error;

#[derive(Debug)]
struct Library {
    // Again, we use a Vector here - this time typed (our type `Item`, or your own definition)
    items: Vec<Item>,
}

fn read_library_file() -> Result<Library, Error> {
    // Implement function body
    Ok (Library{ items: vec![] })
}

fn write_library_file() {
    // Implement function body
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Your variable holding the library read from file
    let mut library = read_library_file()?;
    // TODO: Implement function body

    // Leave that line, please
    Ok(())
}
