//! # Aufgabe 2
//!
//! ## Thema
//! - Stack und Heap
//! - Copy und Move-Semantiken
//! - Clone
//!
//! ## Ziel
//! - Der Code kompiliert und läuft ohne Panic durch
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//! ## Hinweise:
//! 
//! ### Copy oder Move?
//! Der Compiler entscheidet, für welche Typen die `Copy`-Semantik verwendet werden kann.
//! (Wir werden später noch sehen, dass wir das Verhalten ein bisschen beeinflussen können)
//! Primitive Typen, wie `i32`, `u128`, `f64` und `char` folgen der `Copy`-Semantik.
//! Typen, die der `Move`-Semantik unterliegen, sind zum Beispiel `String` und `Vec`.
//! Der Hauptgrund ist, dass sie keine feste Größe haben.
//! Bei der Copy-Semantik fügt der Compiler in den Maschinencode Kopieranweisungen ein.
//! Dazu muss er angeben, wie viel Bytes kopiert werden müssen.
//! Bei einem `Sting` oder `Vec` ist zur Zeit des Kompilierens aber noch nicht klar, wie groß die
//! Variablen sind, deshalb ist kein `Copy` möglich.
//! Es gibt noch andere Gründe, warum Typen nicht `Copy` sein können, wir werden einige noch
//! beleuchten.
//!
//! ### Clone
//! Manchmal wollen wir eine Kopie von Variablen haben, deren Typ nicht der `Copy`-Semantik
//! unterliegt.
//! Das ist zum Beispiel bei Funktionsaufrufen der Fall, wenn wir die Variable danach noch mal
//! brauchen.
//! Bei vielen Typen können wir explizit eine "tiefe" Kopie mit der Methode `clone()` anfordern.
//! Bei Typen, die Daten auf dem Heap speichern (wie `Sting` und `Vec`) sorgt `clone()` dafür, dass
//! die Daten auf dem Heap tatsächlich kopiert werden, am Ende liegen die Daten einmal mehr auf
//! Heap.
//! Die Ursprungsvariable und ihr "Klon" zeigen ab sofort auf verschiedene Daten, verändert man den
//! Inhalt der einen Variable, ändert sich der Inhalt der anderen nicht:
//! ```
//! let text = String::from("Ich bin das Original");
//! let mut klon = text.clone();
//! // Hier sind die Zeichen noch gleich
//! assert_eq!(text,klon);
//! //Aber die Heap-Adressen sind verschieden
//! assert_ne!(text.as_ptr(),klon.as_ptr())
//! klon = String::from("Ich bin ein Klon");
//! // assert_ne vergleicht hier tatsächlich die Inhalte.
//! assert_ne!(text, klon);
//! // Die Adressen im Heap sind auch verschieden
//! assert_ne!(text.as_ptr(),klon.as_ptr())
//! ```
//! ### Zu dieser Aufgabe
//! Schauen Sie sich an, welche der Funktionsparameter der `Copy`-Syntax unterliegen und welche der
//! `Move`-Syntax.
//! Fügen Sie bei den ersten Aufrufen von `print_` in `main` genau dort ein `.clone()` hinzu, wo es nötig ist.
//! Schreiben Sie danach für die Typen, die `Move` sind, Funktionen, die ihren Parameter wieder
//! zurückgeben.
//! Passen sie danach den zweiten Funktionsaufrufabschnitt in `main` so an, dass ihre neuen
//! Funktionen aufgerufen werden.

fn print_int(value: i32) {
    println!("{}", value);
}

fn print_float(value: f64) {
    println!("{}", value);
}

fn print_char(value: char) {
    println!("{}", value);
}

fn print_str_lit(value: &str) {
    println!("{}", value);
}

fn print_vec(value: Vec<i32>) {
    println!("{:?}", value);
}

fn print_string(value: String) {
    println!("{}", value);
}

//Eventuell weitere Funktionen
//TODO

fn main() {
    let my_int: i32 = 0228;
    let my_float: f64 = 0.9;
    let my_char: char = 'c';
    let my_str_lit: &str = "hello rust class";
    let my_vec: Vec<i32> = vec![5, 20, 300];
    let my_str: String = "hello rust class".to_string();

    // Bei einigen Aufrufen muss ein clone hinzugefügt werden, bei anderen nicht.
    print_int(my_int); // TODO ?
    print_float(my_float); // TODO ?
    print_char(my_char); // TODO ?
    print_str_lit(my_str_lit);// TODO ?
    print_vec(my_vec);// TODO ?
    print_string(my_str);// TODO ?

    println!("{my_int}, {my_float}, {my_char}, {my_str_lit}, {:?}, {my_str}", my_vec);

    // Kommentieren Sie jeweils eine der beiden Zeilen aus, je nachdem, ob die Variable
    // der `Copy`-  oder `Move`-Syntax unterliegt.
    // Die `return_and_print`-Funktionen müssen Sie selber implementieren

    //print_int(my_int);
    //let my_int = return_and_print_my_int(my_int);

    //print_float(my_float);
    //let my_float = return_and_print_my_float(my_float);

    //print_char(my_char);
    //let my_char = return_and_print_my_char(my_char);
    
    //print_str_lit(my_str_lit);
    //let my_str_lit = return_and_print_my_str_lit(my_str_lit);
    
    //print_vec(my_vec);
    //let my_vec = return_and_print_my_vec(my_vec);
    
    //print_string(my_str);
    //let my_str = return_and_print_my_str(my_str);
    
    println!("{my_int}, {my_float}, {my_char}, {my_str_lit}, {:?}, {my_str}", my_vec);
}
