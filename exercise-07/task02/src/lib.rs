//! # Aufgabe 02
//!
//! ## Thema
//! - Operator `?` im Kontext vn `Result<T, E>` verstehen
//!
//! ## Aufgabe / Ziel
//! - Die Funktion `read_file()` so umschreiben, dass weder if/else noch `unwrap()` genutzt werden
//! - Zusammenfassen der Logik unter Nutzung des Operators `?`
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo clippy
//! $ cargo test
//! ```
//!

use std::fs::OpenOptions;
use std::io;
use std::io::{BufReader, Read};

pub fn read_file(name: &str) -> Result<String, io::Error> {
    // TODO Rewrite the whole block below and, instead of using if/else, only use "?" operator
    // Hint: Check the std documentation on the different function calls so see where we have to deal with Result<T, E>
    let file = OpenOptions::new().read(true).write(true).open(name);
    if file.is_ok() {
        let mut reader = BufReader::new(file.unwrap()); // TODO Get rid of the unwrap()
        let mut content = String::new();

        reader.read_to_string(&mut content)?;
        Ok(content)
    } else {
        Err(file.err().unwrap()) // TODO Get rid of the unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::any::{Any, TypeId};
    use std::io::ErrorKind;

    #[test]
    fn test_open_existing_file() {
        let t = read_file("src/lib.rs").unwrap();
        assert_eq!(TypeId::of::<String>(), Any::type_id(&t));
    }
    #[test]
    fn test_open_nonexistent_file() {
        let t = read_file("src/lib.rr").unwrap_err();
        assert_eq!(t.kind(), ErrorKind::NotFound);
    }
    #[test]
    fn test_open_insufficient_file() {
        let t = read_file("insufficient.txt").unwrap_err();
        assert_eq!(t.kind(), ErrorKind::PermissionDenied);
    }
}
