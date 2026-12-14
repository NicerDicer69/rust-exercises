//! # Aufgabe 1
//! 
//! ## Ziel
//! - Der Code kompiliert.
//!
//! ## Themen 
//! - Statements
//! - Die main-Funktion
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ rustc main.rs
//! ```
//!
//! ## Hinweise
//! Jedes kompilierbare Programm braucht eine "Einstiegsfunktion".
//! Die Anweisungen innerhalb des Blocks dieser Funktion werden immer dann ausgeführt, wenn das
//! Programm startet.
//! Ohne Startpunkt wüssten Betriebssystem und Maschine nicht, was sie ausführen sollten.
//!
//! In Rust nennt man diese Funktion `main`. Normalerweise sieht sie so aus:
//! ```ignore
//! fn main() {
//!     // Befehle, die bei Programmstart ausgeführt werden...
//! }
//! ```
//! Eine mögliche Anweisung ist die Variablendeklaration und Wertzuweisung. Mit
//! ```ignore
//! let x = 5;
//! ```
//! wird eine Variable `x` deklariert und ihr Wert auf 5 festgelegt.

fn main () {
    let p = 7 // TODO
    println!("{}", p);
    //TODO
