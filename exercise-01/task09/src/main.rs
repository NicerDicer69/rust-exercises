//! # Aufgabe 9
//!
//! ## Ziel
//! - Der kompilierte Code läuft ohne Panic durch
//!
//! ## Themen
//! - Blocks und Shadowing (Fortsetzung)
//!
//! ## Wie überprüfe ich meinen Code?
//! ```sh
//! $ cargo run
//! ```
//!
//! ## Hinweise
//! Wir haben bereits gesehen:
//! - Dass Blöcke Anweisungen bündeln
//! - Dass ein Ausdruck am Ende eines Blockes der Rückgabewert dieses Blockes ist
//! - Dass Blöcke ansonsten den "Unit Typ" `()` zurückgeben.
//!
//! Wir haben ebenfalls gesehen, dass die Neudeklaration einer Variable die alte Variable
//! überlagert, was als "Shadowing" bezeichnet wird.
//!
//! Jetzt ist der Moment, sich genauer anzuschauen, was genau mit Variablen an der Grenze eines
//! Blockes passiert.
//! Grundsätzlich gilt:
//! - Innere Blöcke können auf Variablen, die in äußeren Blöcken deklariert wurden, zugreifen
//! - Äußere Blöcke können auf Variablen, die in inneren Blöcken deklariert wurden, nicht zugreifen.
//! - Mit dem Ende eines Scopes verschwinden alle Variablen, die darin deklariert wurden.
//! Dieses Phänomen nennt man "Dropping" und wir werden es später noch beleuchten.
//! - Variablen, die in einem inneren Scope neu deklariert werden, "shadowed" die entsprechenden
//! Variablen des äußeren Scopes so lange, bis der innere Scope endet.
//!
//! In Beispielen: Hier würde ein Kompilierfehler entstehen:
//! ```ignore
//! fn main() {
//!     let a = 5;
//!     {
//!         let b = 3;
//!     }
//!     //erzeugt einen Fehler, auf b kann nicht mehr zugegriffen werden
//!     println!("{}", a + b);
//! }
//! ```
//! Hier überdeckt die Deklaration des inneren Scopes die des äußeren nur teilweise:
//! ```ignore
//! let a = 3;
//! {
//!     println!("{}",a); // => 3
//!     let a = a + 2;
//!     println!("{}",a); // => 5
//!
//! }
//! println!("{}",a); // => 3
//! ```
//! ### Zu dieser Aufgabe
//! Ziel ist, zu erkennen, welchen Wert die Variablen an den Stellen des jeweiligen `assert_eq!`
//! haben werden.
//! Es geht also nicht ums Programmieren oder Fehlererkennen, sondern nur um die Analyse.
//! Die `testX`-Variablen sind so zu setzen, dass keine Assertion eine Panic auslöst.
//!
//!
#[allow(unused)]
fn main() {
    let a: i32 = 4;
    {
        let b: i32 = 7;

        let test1: i32 = todo!(); //TODO
        assert_eq!(test1, a);

        let a: i32 = a + b;

        let test2: i32 = todo!(); //TODO
        assert_eq!(test2, a);

        let c: i32 = {
            let d: i32 = a;

            let test3: i32 = todo!(); //TODO
            assert_eq!(test3, d);

            let a = "hallo";
            d * 2
        };

        let test4: i32 = todo!(); //TODO
        assert_eq!(test4, c);

        let d: i32 = c - b;

        let test5: i32 = todo!(); //TODO
        assert_eq!(test5, d);
    }
    let b: i32 = 1;
    let c: i32 = a * b;

    let test6: i32 = todo!(); //TODO
    assert_eq!(test6, c);
}
