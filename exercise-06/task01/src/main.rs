//! # Aufgabe 1
//!
//! ## Themen:
//! - Struct-Syntax, -Initialisierung, -Zugriff
//!
//! ## Ziel:
//! - Der Code kompiliert und läuft ohne Fehler durch
//!
//! ## Hinweise
//! In dem folgenden Code sind Fehler enthalten, die Sie korrigieren müssen.
//! Damit es nicht zu einfach ist, gibt es keine `TODO`-Angaben.
//! Sie müssen also selber die Zeilen finden, die nicht korrekt sind.
//! 

#[derive(Debug)]
struct Screw {
    length: u32,
    head_diameter: f64
    head_type: String
}

fn main() {
    let screw1 = screw {
        length: 40
        head_diameter: 6,
    }
    println!("Schraube1: {screw1:?}");
    let screw2 = Screw {
        length: 30,
        head_diameter: 4,
        head_type: "Phillips"
    };
    println!("Schraube2: {screw2:?}");
    println!("Länge von Schraube 1: {}", screw1[length]);
    screw2.head_diameter = 4.5;
    println!("Neue Schraube2: {screw2}");
}
