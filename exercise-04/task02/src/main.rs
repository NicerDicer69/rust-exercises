//! # Aufgabe 02
//!
//! ## Thema
//! - Regeln von Borrowing korrekt anwenden
//!
//! ## Ziel
//! - Der Code kompiliert und alle Ausgaben sind korrekt
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//!
//! ## Teilaufgaben
//! Analysieren Sie das Programm und beheben Sie die kleinen Fehler im Umgang mit den Variablen.
//! Die Ausgabe (drei println!()) soll fehlerfrei und korrekt sein.

fn alex(original_text: &str) {
    println!("Alex says: {}", original_text);
}

fn robert(text: &String) {
    println!("{} Robert.", text);
}

fn anna(original_input: &mut str) {
    original_input.push_str("!");
}

fn main() { //
    let mut a = String::from("Hello");
    let ref1 = &a;
    let ref2 = &a;
    let ref3 = &mut a;
    alex(ref1);
    {
        anna(ref3);
    }
    robert(ref2);
    println!("a in main(): {}", a);
}
