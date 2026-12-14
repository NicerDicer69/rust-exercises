//! # Aufgabe 2
//! 
//! ## Thema
//! - Eingabe lesen (oberflächlich)
//! - use und der Doppel-Doppelpunkt (tatsächlich)
//!
//! ## Ziel
//! - Der Code kompiliert und läuft ohne Panic durch
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//! ACHTUNG: Bei dieser Aufgabe müssen sie Umgebungsvariablen und Kommandozeilenparameter setzen,
//! damit es funktioniert!
//!
//! ## Hinweise
//! 
//! Zum Thema "Eingabe von Außen" lassen sich schlecht testbare Aufgaben schreiben,
//! deshalb nutzen wir die Übung für eine kleine Einführung in `use` und den Doppel-Doppelpunkt
//!
//! ### Der Doppel-Doppelpunkt (Oder Gültigkeitsbereichsoperator?!?)
//!
//! In `env::args()` taucht der Doppel-Doppelpunkt auf.
//! Wir werden später noch genauer sehen, was er ist und was er tut, fürs Erste ist aber wichtig,
//! dass Gültigkeitsbereiche (oder "Scopes") in Rust unter Umständen Namen besitzen können.
//! In dem Beispiel haben wir (irgendwo anders) einen Scope namens `env`.
//! Innerhalb dieses Scopes liegt die Funktion `args`.
//! Wir könnten die Funktion `args` in unserem Scope neu definieren:
//! ```ignore
//! fn args() -> i32 {
//!     4
//! }
//!
//! fn main() {
//!     let a1 = args();
//!     let a2 = env::args();
//! }
//! ```
//! Wenn wir eine Funktion nutzen, geht der Compiler die Gültigkeitsbereiche "nach oben".
//! Er schaut zunächst, ob es im aktuellen Gültigkeitsbereich eine Funktion `args` gibt.
//! Falls nicht, schaut er in den Gültigkeitsbereich, in dem der aktuelle Gültigkeitsbereich liegt.
//! Wenn auch dort die Funktion nicht definiert ist, schaut er in den Gültigkeitsbereich, in dem der
//! Gültigkeitsbereich liegt.
//! Und so weiter ... bis er im "globalen" Gültigkeitsbereich angekommen ist.
//! Wenn er die Funktion auch da nicht findet, gibt er einen Fehler zurück.
//! Was der Compiler aber nie von alleine tut: In andere Gültigkeitsbereiche absteigen.
//! Dafür brauchen wir den Doppel-Doppelpunkt.
//! Der Compiler sucht dann nicht nach `args`, sondern nach `env`.
//! Sollte er `env` finden, schaut er, ob es in `env` eine Funktion `args` gibt, auf die er
//! zugreifen kann.
//! Falls er `env` nicht findet, oder innerhalb von `env` kein `args` findet, gibt er wieder eine
//! Fehlermeldung aus.
//! Der benannte Gültigkeitsbereich `std` ist immer im globalen Gültigkeitsbereich verfügbar.
//! Von dort können wir in verschiedene Bereiche absteigen, um schon geschriebene Funktionen zu
//! nutzen.
//! 
//! ### use 
//! Benannte Gültigkeitsbereiche können sehr verschachtelt sein.
//! Gerade `std` ist sehr stark unterteilt.
//! Die vollständige "Adresse" der Funktion, die einen Zugriff auf die Standardeingabe zurückgibt,
//! ist zum Beispiel:
//! ```ignore
//! std::io::stdin()
//! ```
//! Wenn wir dann noch andere Funktionen aus `std::io` verwenden wollen, wird es irgendwann mühsam,
//! immer `std::` davor schreiben zu müssen.
//! Hier kommt `use` ins Spiel. Mit:
//! ```ignore
//! use std::io;
//! ```
//! sagen wir dem Compiler: "Jedes Mal, wenn wir `io` schreiben, meinen wir eigentlich `std::io`."
//! Der Compiler ersetzt dann die Erwähnungen von `io`.
//! Wichtig `use`-Anweisung sind selbst "scoped".
//! Sie können use in jedem Gültigkeitsbereich verwenden, jedes `use` gilt für seinen
//! Gültigkeitsbereich und die Gültigkeitsbereiche darin, die kein `use` verwenden, welches es
//! überschreibt.
//! ```ignore
//! use std::io;
//!
//! fn microsoft_legal_stuff() {
//!     use std::os::windows::io;
//!     let a: io::BorrowedHandle;
//!     // usw.
//! }
//!
//! fn main() {
//!     {
//!         use std::os::wasi::io;
//!         // innerhalb dieses Blocks steht `io` ab sofort für `std::os::wasi::io`
//!         //....
//!     }
//!     // `io` ist hier `std::io`, was keinen `BorrowedHandle` kennt. Kompilierfehler!
//!     let a = io::BorrowedHandle;
//!     //...
//! }
//! ```

use std::env;
use std::io //TODO

#[allow(unused)]
fn main() {
    let mut line=  String::new();
    io::stdin().read_line(&mut line);
    assert_eq!(line, "Hi");
    let mut args = args(); //TODO
    // Die folgende Zeile greift auf das "nullte" `arg` zu, typischerweise der Name des Programms
    let _zeroth = args.next().unwrap();
    // Die folgende Zeile greift auf das erste `arg` zu
    let  first = args.next().unwrap();
    assert_eq!(first, "test");
    // Die folgende Zeile greift auf die Umgebungsvariable "UEBUNG" zu und löst eine Panic aus,
    // sollte sie nicht existieren:
    let envvar = env::var("UEBUNG").unwrap();
    assert_eq!(envvar, "Ja");
}
