//! # Aufgabe 01
//!
//! ## Thema
//! - String Verständnis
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
//! ## Erklärungen
//! Der neu eingeführte Datentyp "String" kann anfangs ein wenig verwirrend wirken.
//! Intern arbeiten wir noch immer mit einem Text, den wir als "string slice" bezeichnen, jedoch können wir diesen nun editieren,
//! was mit einem "string literal" nicht möglich ist.
//! Der Grund dafür ist, dass wir uns je nach Datentype in unterschiedlichen Speicherbereichen befinden.
//!
//! Der Datentyp "String" arbeitet intern mit einem weiteren Datentyp,
//! der für uns die Zeichen (Characters) in einer Byte-Collection (vec<u8>) verwaltet.
//! Genauer gesagt haben wir nun _zwei_ Variablen und _zwei_ Positionen im Speicher,
//! mit denen wir arbeiten, müssen uns aber nur um eine der beiden selbst kümmern.
//!
//! ## Teilaufgaben
//! Um ein besseres Verständnis davon zu erhalten, nutzen Sie das unten stehende kleine Programm.
//! Editieren Sie an verschiedenen Stellen und lassen Sie sich immer wieder
//! die Speicherpositionen der Variablen und Daten anzeigen.
//!
//! Erweitern Sie Ihr Programm so, dass Ausgaben sowohl als Bytes als auch Chars ausgegeben werden.
//! Arbeiten Sie ebenfalls mit unterschiedlichen Zeichen, bspw. Emojis oder anderen Zeichensätzen wie Japanisch/Griechisch usw.
//! Vergleichen Sie die Ausgaben mit der Unicode-Tabelle (https://symbl.cc/en/unicode-table/#latin-extended-a).

use std::any::type_name_of_val;

fn main() {
    let my_string: String = String::from("Hello!");

    println!(
        "{:p} - Type: {:?}",
        &my_string, // Stored in "stack" segement of memory
        type_name_of_val(&my_string) // "String" - We know that!
    );
    println!(
        "{:p} - Type: {:?}",
        my_string.as_ptr(), // Stored in "heap" segment of memory
        type_name_of_val(&my_string.as_ptr()) // Do you recognize the type here?
    );
}
