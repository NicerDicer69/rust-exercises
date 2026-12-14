//! # Aufgabe 3
//!
//! ## Ziel
//! - Der Code kompiliert
//!
//! ## Themen
//! - Typen
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! $ cargo build
//! ```
//!
//! ## Hinweise
//!
//! ### Variablentypen
//! Jede Variable hat in Rust einen (Daten-)Typ (Unterschiede siehe Vorlesung).
//! Der Typ einer Variable kann (im Gegensatz zu Python) nicht mehr verändert werden, auch dann
//! nicht, wenn die Variable als `mut` gekennzeichnet ist.
//! Es ist möglich, eine Variable zu deklarieren, ohne ihr einen Wert zuzuweisen.
//! Dabei muss der Typ angegeben werden:
//! ```ignore
//! let a: i64;
//! let mut b: bool;
//! ```
//! Ist die Variable nicht `mut`, darf ihr später nur einmal ein Wert zugewiesen werden.
//!
//! Eine Übersicht über Variablentypen ist in den Folien zur Übung zu finden.
//!
//! ### Typkompatibilität
//! Nicht jeder Typ kann jeden Wert annehmen und nicht jede Operation funktioniert mit jedem Typ.
//! Der Compiler prüft, ob die Typen kompatibel sind, gerade bei Variablen sind Grenzfälle wie eine
//! Division durch null aber nie ausgeschlossen.
//! Wenn also der Compiler keine Fehler ausgibt, heißt das nicht, dass alles immer kompatibel ist.
//! Der Compiler prüft lediglich, ob die festen Werte passen und die Typen formal miteinander
//! verrechnet werden können.
#[allow(unused_doc_comments)]
fn main() {
    let a: i32;
    // TODO
    println!("{}", a); // Ausgabe egal
    let b: i32; //TODO
    b = 7;
    println!("{}", b);
    b = b + a;
    println!("{}", b);
    // Hier soll der Wert von c gleich bleiben
    let c: u32 = -1; // TODO
    println!("{}", c);
    // Hier soll der Typ und der "mathematische Wert" von d gleich bleiben
    let d: f64 = 7; //TODO
    println!("{}", d);
    let e: i64; //TODO
    e = 10 + b;
    println!("{}", e);
    // Hier soll der Wert von f gleich bleiben
    let f: u64 = -5;
    println!("{}", f);

    // Es ist manchmal möglich, Typen zu "casten", also in einen anderen Typ umzuwandeln. Dabei
    // können Informationen verloren gehen, weshalb so etwas in der Regel vermieden werden soll
    // Das Schlüsselwort für Castings ist `as`, häufig müssen Klammern verwendet werden:
    // ```ignore
    // let s = t as f64;
    // let q = (s as i128) * 5
    // ```
    let f: f64;
    f = d + b;
    println!("{}", b);
}
