//! # Aufgabe 2
//!
//! ## Ziel
//! - Der Code kompiliert.
//!
//! ## Themen
//! - Variablendeklaration
//! - Veränderbarkeit
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo check
//! ```
//!
//! ## Hinweise
//! Variablen werden in der Programmierung genutzt, um Werte zu speichern.
//! "Speichern" meint hier "Für die Laufzeit des Programmes"
//! (wenn das Programm zu Ende ist, sind die Werte verloren).
//! Im Gegensatz zu Python müssen Variablen deklariert werden.
//! Damit wird dem Compiler signalisiert, dass er entsprechende Befehle für das Speichern der Variable im Arbeitsspeicher in die Binary packen soll.
//! Die Deklaration erfolgt mit dem Schlüsselwort `let`:
//! ```ignore
//! let p = 3;
//! let f = "Hallo";
//! let c = f;
//! ```
//! Obwohl sie "Variablen" heißen, sind Variablen in Rust gar nicht so "variabel".
//! Um eine Variable später ändern zu können, muss das Schlüsselwort `mut` nach dem Schlüsselwort
//! `let` folgen:
//! ```ignore
//! let mut a = 3.3;
//! a = 4.0;
//! ```
//!

fn main() {
    // TODO
    println!("{}", a); // Was hier ausgegeben wird, ist für die Aufgabe egal
    let b = 4; //TODO
    b = a + 2;
    println!("{}", b);
}
