//! # Aufgabe 02
//!
//! ## Thema
//! - Einführung in das Thema "Modules"
//! - Pattern: Enums nutzen und korrekt zerlegen/prüfen
//!
//! ## Ziel
//! - Der Code kompiliert, alle Tests laufen fehlerfrei durch
//! - Verständnis für das Arbeiten mit modules und pattern
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo clippy
//! $ cargo test
//! ```
//!
//! ## Vorinformationen
//! Dieses Projekt ist als `lib`-Crate erstellt, um Ihnen mehr Möglichkeiten für Tests zu geben.
//!
//! ## Teilaufgaben
//!
//! ### 1) Einführen von Modulen für die Anwendung
//! Aktuell befindet sich der gesamte Quellcode inkl. aller Datentypen in einer Datei, der `main.rs`.
//! Führen Sie ein neues Modul names `library` ein, welches mehrere Untermodule verwaltet (pro Item-Type ein Modul).
//! Sie können die Zwischenschritte über `cargo test` prüfen.
//!
//! Hilfreiches:
//! - Arbeiten Sie nach dem Prinzip "Separation of Concern", sauber und strukturiert
//!   - Module können Untermodule besitzen (nesting)
//! - Nutzen Sie die Möglichkeiten zur Einschränkung von Sichtbarkeiten (Visibility)
//!   - Geben Sie nur das unbedingt notwendige an Daten frei (bspw. _keine Struct-Felder_)
//! - Testen Sie unterschiedliche Regeln wie `pub` vs. `pub(crate)`
//!   - Schreiben Sie eigene Integration-Tests (Daten `tests/integrations.rs`)
//!
//! ### 3) `match` und Pattern
//! Nutzen Sie Ihr neu erworbenes Wissen über die Kontrollstruktur `match` und bauen Sie Ihre Anwendung
//! entsprechend um. Nutzen Sie `match` vor allem, um durch `?` erzeugte Rückgaben wie `Option` oder `Result` korrekt aufzulösen.
//! Ihr Quellcode sollte danach keine `unwrap()` mehr enthalten!

#![allow(dead_code, unused_imports)]

pub mod library;
use crate::library::Library;
use crate::library::author::Author;
use crate::library::book::Book;
use crate::library::movie::Movie;
use crate::library::newspaper::Newspaper;
//Alternative für kürzere Schreibweise finde ich aber leicht unübersichtlich
//use crate::library::{Library, author::Author, book::Book, movie::Movie, newspaper::Newspaper};


use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum Item {
    Book(Book),
    Newspaper(Newspaper),
    Movie(Movie),
}

// Implementation block for type Library
// Implementation block for type Author

// Implementation block for type Book


// Implementation block for type Newspaper


// Implementation block for type Movie

// Compact read_file function with optional input parameter
fn read_library_file(name: Option<&str>) -> Result<Library, Box<dyn Error>> {
    //  Open file in working directory
    let library_file = File::open(name.unwrap_or("library.json"))?;
    // Create read buffer
    let reader = BufReader::new(library_file);
    // Configure serde parsing and read JSON file into buffer created before
    let library = serde_json::from_reader(reader)?;
    Ok(library)
}

// Compact write_File function
fn write_library_file(library: &Library) -> Result<(), Box<dyn Error>> {
    //  Create or open file in working directory
    let library_file = File::create("library_new.json")?;
    // Create write buffer
    let mut writer = BufWriter::new(library_file);
    // Configure serde parsing and write JSON file into buffer created before
    serde_json::to_writer_pretty(&mut writer, library)?;
    // Write actual file if serde did not fail
    writer.flush()?;
    // Process return values
    Ok(())
}

fn run_library() -> Result<(), Box<dyn std::error::Error>> {
    // First step: Load file into custom type "Library"
    let mut library = read_library_file(None)?;

    println!("Items in vector: {}", library.len());

    library
        .add(Item::Movie(Movie::new(
            "The Day After Tomorrow".to_string(),
            2004,
        )))
        .add(Item::Book(Book::new(
            "Der Rabe und sämtliche Gedichte".to_string(),
            2020,
            Author::new("Edgar Allan Poe".to_string(), 1809),
        )));

    println!("Items in vector: {}", library.len());

    // Final step: Write all changes back to file
    write_library_file(&library)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_content_old() {
        match read_library_file(None) {
            Ok(library) => {
                assert_eq!(library.len(), 11);
            }
            Err(e) => panic!("{:?}", e),
        }
    }

    #[test]
    fn test_file_content_new() {
        match run_library() {
            Ok(()) => {}
            Err(e) => panic!("run_library fehlgeschlagen: {:?}", e),
        }
        match read_library_file(Some("library_new.json")) {
            Ok(library) => {
                assert_eq!(library.len(), 13);
            }
            Err(e) => panic!("{:?}", e),
        }
    }

    #[test]
    fn test_submodule_types() {
        use crate::library;
        use crate::library::book;
        use crate::library::movie;
        use crate::library::newspaper;
    }
}
