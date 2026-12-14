//! # Aufgabe 1
//! 
//! ## Thema
//! - Funktionsdeklarationen
//! - Funktionsparameter
//! - Funktionsrückgabewerte
//!
//! ## Ziel
//! - Der Code kompiliert und läuft ohne Panic durch
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//!
//! ## Hinweise
//!
//! ### Funktionen
//!
//! Funktionen beginnen in Rust mit dem Schlüsselwort `fn`.
//! Danach folgt der Name der Funktion.
//! Funktionsnamen werden (wie Variablennamen) klein geschrieben.
//! Nach dem Namen folgt die Parameterliste (siehe nächster Abschnitt).
//! Wenn die Funktion keine Parameter hat, müssen trotzdem leere Klammern angegeben werden.
//! Der folgende Code würde nicht kompilieren:
//! ```ignore
//! fn meine_funktion {
//! // Anweisungen.....
//! } 
//! ```
//! Nach den Parametern kann ein Rückgabewert definiert werden (siehe übernächster Abschnitt).
//! Danach folgt ein Block.
//! Aus dem Block (und damit aus der Funktion) können Sie mit der Anweisung `return` springen.
//! Das geht auch in Blöcken innerhalb der Funktion:
//! ```ignore
//! fn verschachtelt() {
//!     let mut a = 5;
//!     let mut b = -2;
//!     loop {
//!         while b < a {
//!             b += 2;
//!             println!("{}",b);
//!             if b > 7 {
//!                 // Springt aus der gesamten Funktion
//!                 return;
//!             }
//!         }
//!         b += a;
//!         a +=10;
//!     }
//! }
//! ```
//!
//! Funktionsnamen sind einmalig.
//! Wenn Sie einen Funktionsnamen für eine weitere Funktion verwenden, gibt der Compiler eine
//! Fehlermeldung.
//!  Das gilt auch, wenn die Parameter/Rückgabewerte verschieden sind.
//! Lesen Sie die nächste Zeile genau dann, wenn sie sich schon etwas mit Programmierung auskennen:
//! (Funktionen in Rust können (noch?) nicht überladen werden)
//! ```ignore
//! fn meine_funktion() {
//!     // Was auch immer...
//! }
//!
//! // Der Kompiler mag es nicht
//! fn meine_funktion(a: i32) {
//!     // usw.
//! }
//! ```
//!
//! Innerhalb anderer Funktionen (wie `main`) können Sie die Funktion aufrufen, indem Sie den Namen
//! gefolgt von den Parametern angeben.
//! Auch hier dürfen sie die Parameterliste nicht weglassen, wenn sie leer ist.
//! Die genauen Gründe werden wir später noch betrachten.
//! Funktionsaufrufe sind in Rust immer Ausdrücke, wenn die Funktion nichts zurück gibt, gibt sie
//! den "Unit Type" zurück.
//! ```
//! fn meine_funktion() {
//!     println!("Good afternoon, world!");
//! }
//!
//! let a = meine_funktion();
//! assert_eq!(a,());
//! 
//! ```
//!
//! ### Funktionsparameter
//! Funktionsparameter werden durch ein Komma getrennt.
//! Für jeden Funktionsparameter muss ein Typ angegeben werden, eine solche Funktion wird nicht
//! kompilieren:
//! ```ignore
//! fn parameters(a, b: i32) {
//!     //irgendwas
//! }
//! ```
//! Innerhalb der Funktion können Sie auf die Parameter zugreifen, als wären es deklarierte und
//! initialisierte Variablen.
//! Wie diese sind die Parameter standardmäßig unveränderlich, können aber in der Parameterliste als
//! veränderlich angegeben werden:
//! ```ignore
//! fn semi_mutable_parameters(mut a: i32, b: i32) {
//!     a -= 14; //Ok
//!     b += a; //b ist nicht mutable. Kompilierfehler!
//!     // ...
//! }
//!
//! ```
//! Wenn sie die Funktion aufrufen, müssen Sie alle Parameter mit den entsprechenden Typen angeben.
//! Sollten Sie zu wenig oder zu viele Parameter angeben oder die Parameter die falschen Typen
//! haben, führt das zu einem Kompilierfehler.
//! Wenn sie sich die Typen vom Compiler durch Inferenz ermitteln lassen, nutzt der Compiler
//! unter anderem ihre Typangaben bei Funktionsparametern, um die passenden Typen zu bestimmen.
//! ```ignore
//! fn important_function(a: u128) {
//!     // irgendwas wichtiges
//! }
//!
//! fn main() {
//!     let var1 = 7; // Der Compiler wählt hier `u128` als Typ...
//!     important_function(var1); // ... weil die Variable hier übergeben wird
//!     let var1: i32 = 7;
//!     important_function(var1); // uh, oh....
//! }
//! ```
//! 
//! ### Rückgabewerte
//! Funktionen können Rückgabewerte haben.
//! Wenn Ihre Funktion einen Rückgabewert haben sollen, müssen Sie nach der Parameterliste `->`,
//! gefolgt von dem Typ des Rückgabewertes angeben.
//! Der Compiler überprüft:
//! - Ob der letzte Ausdruck des Funktionsblocks den gleichen Typ hat wie der Rückgabewert
//! - Ob der Ausdruck hinter einem eventuellen `return` den gleichen Typ hat wie der Rückgabewert
//! - Ob in der ausrufenden Funktion der Typ des Rückgabewertes zu den anderen Typen passt.
//! Auch hier wird wieder Inferenz verwendet:
//! ```ignore
//! fn less_important_function(p: f64) -> i64 {
//!     let a = 5; //ist hier i64
//!     if p < 4 {
//!         return ( p as i64) - 4_i64;
//!     }
//!     a
//! }
//!
//! fn main() {
//!     let v = less_important_function(70.0); // ist ebenfalls i64
//!     let v = less_important_function(28); // uh, oh...
//! }
//! ```
//! ### Wichtiger Hinweis zu den Aufgaben
//!
//! Verändern Sie hier *wirklich* nur die Zeilen, die mit einem TODO markiert sind,
//! selbst wenn der Compiler Ihnen etwas anderes empfiehlt.
//! Es ist möglich, und auf den Compiler zu hören, kann hier zu Folgefehlern führen.
//! ### Wichtiger Hinweis zu den Aufgaben
//!
//! Verändern Sie hier *wirklich* nur die Zeilen, die mit einem TODO markiert sind,
//! selbst wenn der Compiler Ihnen etwas anderes empfiehlt
//! Es ist möglich, und auf den Compiler zu hören, kann hier zu Folgefehlern führen.

fn function1 -> i32 { //TODO
    println!("Hi from function 1");
    return 7; //TODO
}

fn function2(a: i32, b: f64) { //TODO
    println!("Hi from function 2");
    a = a + (b as i32) - 18;
    println!("a is now {a}");
}

fn function3() -> i32 {
    let var: i16 = 27; //TODO
    println!("Hi from function 3");
    var
}

fn function4(one: i32, two: i64, three: char) -> (i64, i64, char) {
    println!("Hi from function 4");
    if one < 0 {
        return (one as i64, two, three);
    }
    (one, -15 + two, 'a'); //TODO
}


fn main() {
    let mut var1: i64 = 7; //TODO
    var1 += function1();
    function2(var1,8); //TODO
    let var2 = function3; //TODO
    let var3 = function4(var2, 17, 'q');
    let var4: i32 = -134; //TODO
    let var5 = var4 + var3.1;
    println!("{} {} {:?} {} {}", var1, var2, var3, var4, var5);

}
