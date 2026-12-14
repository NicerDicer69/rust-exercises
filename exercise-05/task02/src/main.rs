//! # Aufgabe 02
//!
//! ## Thema
//! - str / String, Textverarbeitung und -analyse
//!
//! ## Ziel
//! - Der Code kompiliert, alle Ausgaben sind korrekt und erwartbar
//! - Verständnis für das Arbeiten mit char erweitern
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//!
//! ## Hinweise
//! Bevor Sie mit der Aufgabe beginnen, lesen Sie sich die Doku zu `char` in der std durch:
//! -> https://doc.rust-lang.org/std/primitive.char.html
//!
//! Zum Einlesen einer Textdatei in eine Variable nutzen wir die Funktionen des Crate `std::fs`.
//! Denken Sie an das korrekte `use`.
//! -> https://doc.rust-lang.org/std/fs/fn.read_to_string.html
//!
//! ## Teilaufgaben
//!
//! ### 1)
//! Schreiben Sie ein Programm, welches im ersten Schritt einen Text von `stdin()` einliest.
//! Analog zum Beispiel der Übungsfolien (F13-15) soll nun eine Analyse der Eingabe vorgenommen werden.
//!
//! Für jedes Wort soll analysiert werden:
//! - Länge des Wortes
//! - Anzahl der Vokale "a, e, i, o, u" (ä/ö/ü/ß müssen nicht gesondert betrachtet werden)
//! - Ausgabe der Analyse nach _jedem_ Wort
//!
//! Schreiben Sie die dafür notwendige Funktion `analyze()` und achten Sie darauf,
//! als Parametertyp nur das absolut notwendige Minimum anzugeben (wir kennen: `String`, `&String`, `&str`).
//! Entscheiden Sie außerdem, ob der Parameter "mutable" sein muss oder nicht.
//!
//! Arbeiten Sie für das Iterieren über Worte mit einer Schleife Ihrer Wahl (Abbruchbedingungen nicht vergessen).
//!
//! ### 2)
//! Im Projektverzeichnis finden Sie eine Textdatei "lorem.txt".
//! Bauen Sie Ihr Programm so um, dass anstatt einer `stdin()`-Eingabe die Textdatei in die Variable `buffer` eingelesen wird.
//! Analysieren Sie den Text danach wie gehabt und geben Sie die Ergebnisse aus.
//!
//! Hinweis: Sie können `Result` usw. hier ignorieren, nutzen Sie nach dem Einlesen (noch!) `unwrap()` zum Entpacken.
//! In einer späteren Übung kommen wir nochmals darauf zurück.
//!

use std::io;

// Function that finds the next whitespace position and returns its index
fn slicer(input: &str) -> usize {
    for (i, c) in input.chars().enumerate() {
        if c == ' ' {
            // TODO: Find a better way for checking for whitespaces
            return i + 1;
        }
    }
    0
}

fn main() {
    println!("Enter your text: ");
    let mut buffer = String::new();
    // TODO: For Subtask 2, replace this with file reading
    let _ = io::stdin().read_line(&mut buffer);
    let text = buffer.trim();
    println!();

    // Your implementation follows
    todo!("Create a full slice from 'text' to start with");
}
