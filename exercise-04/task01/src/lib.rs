//! # Aufgabe 01
//!
//! ## Thema
//! - Ownership und Borrowing im Kontext von Funktionen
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
//! In der main()-Funktion sind Variablen und Funktionsaufrufe für Sie vordefiniert.
//! Vervollständigen Sie die Funktionen so, dass folgende Aufgaben erfüllt sind:
//!
//! - Schreiben Sie eine Funktion, die Ownership von einem String übernimmt und die Daten ausgibt
//! - Schreiben Sie eine Funktion, die einem String ausleiht (borrow) und die Daten ausgibt
//! - Schreiben Sie eine Funktion, die einem String ausleiht (borrow) und die Daten verändert
//! - Schreiben Sie eine Funktion, die Ownership von einem Vec von Integer übernimmt.
//!   - Der Typ "Vektor von Integern" (nicht als Referenz) ist üblicherweise so etwas wie `Vec<i32>`
//!   - Die Funktion soll einen neuen Vec mit den Daten vom Parameter multipliziert mit 2 zurückgeben
//! - Schreiben Sie eine Funktion, die zwei Floats (64-bit) ausleiht und das Produkt der Werte ausgibt
//! - Schreiben Sie eine Funktion, die Ownership eines Tuple übernimmt (eigene Definition) und einen beliebigen Wert aus diesem ausgibt.
//!   - Passen Sie in dem Test die Tupeldefinition entsprechend an
//!   - Schreiben Sie eine zweite Funktion, die das gleiche Tuple ausleiht und ebenfalls einen beliebigen Wert aus diesem ausgibt.

// Function that takes Ownership of String and prints the data
fn string_own(s: todo!()) {
    todo!();
}

// Function that borrows a String and prints the data
fn string_borrow(s: todo!()) {
    todo!();
}

// Function that borrows a String and alters the data
// Result is _not_ printed here
fn string_borrow_mutate(s: todo!()) {
    todo!();
}

// Function that takes Ownership of a Vec of Integers, returns other Vec mit content multiplied by 2
fn vec_multi(todo!()) -> todo!() {
    let mut res = Vec::new();
    todo!();
}

// Function that borrows two floats and prints their product
fn float_multi(todo!()) {
    todo!();
}

// Function that takes Ownership of a tuple and prints _one field_ of your choice
fn tuple_own(t: todo!()) {
    todo!();
    tuple_borrow(&t);
}

// Function that borrows a tuple and prints _one field_ of your choice
fn tuple_borrow(t: todo!()) {
    todo!();
}

#[cfg(test)]
mod tests {
    use super::*;

    
    #[test]
    fn test_string_own() {
        let s = String::from("Test");
        string_own(s);
    }

    #[test]
    fn test_string_borrow() {
        let s = String::from("Test");
        let s_init = s.clone();
        let s_ref = &s;
        string_borrow(s_ref);
        assert_eq!(s, s_init);
    }

    #[test]
    fn test_string_borrow_mutate() {
        let mut s = String::from("Test");
        let s_init = s.clone();
        string_borrow_mutate(&mut s);
        println!("{s}");
        assert_ne!(s, s_init);
    }

    #[test]
    fn test_vec_multi() {
        let v = vec![2, 3, 5, 7];
        let v = vec_multi(v);
        assert_eq!(v, vec![4, 6, 10, 14]);
    }

    #[test]
    fn test_float_multi() {
        let f1: f64 = 3.5;
        let f2: f64 = 0.5;
        float_multi(&f1, &f2);
    }

    #[test]
    fn test_tuple_own() {
        let tuple = todo!(); // TODO Tupel entsprechend ihrer Funktion initialisieren
        tuple_own(tuple);
    }


}
