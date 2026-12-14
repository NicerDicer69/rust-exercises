//! # Aufgabe 1
//!
//! ## Thema
//! - Stack und Heap
//! - Copy und Move-Semantiken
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
//! Erklärungen zum Stack und dem Heap finden Sie in den Folien.
//! Für diese Übung verwenden wir außerdem Methoden, die mit Adressen von Variablen arbeiten.
//! Die genauen Details sehen wir später, wenn wir uns Referenzen anschauen. Fürs erste:
//! 
//! Die Adresse einer Variablen ist der Ort im Arbeitsspeicher, an dem sie gespeichert wird.
//! Wir können auf diese Adresse zugreifen wenn wir den Referenzierungs-Operator verwenden.
//! Den Rückgabewert des Operators (also die Adresse) können wir in einer neuen Variablen speichern.
//! ```
//! let a = 8;
//! let a_address_1 = &a;
//! // Adressen können wir mit der Flag 'p' in die Standardausgabe schreiben
//! println!("Die Adresse von a ist {:p}", a_address_1);
//! let a_address_2 = &a;
//! // innerhalb eines Blocks bleibt die Adresse gleich:
//! assert_eq!(a_address_2, a_address_1);
//! ```
//! Wenn wir "Copy"-Semantiken verwenden, erstellt Rust Kopien der Variablen.
//! Damit ändert sich die Adresse der Kopie.
//! Wenn die Variable auf dem Stack gespeichert ist, ändert sich die Adresse auch bei einem "Move".
//! Daten, die nicht auf dem Stack gespeichert werden können (wie Strings oder Vecs) haben intern
//! die Adresse ihrer Daten auf dem Heap gespeichert.
//! Diese Adresse kann man bei Strings mit `.as_ptr()` bekommen.
//! ```ignore
//! let b = String::new();
//! let b_address = b.as_ptr();
//! println!("Adresse der Daten auf dem Heap: {b_address:p}");
//! ```
//! Alleine durch den Move ändert sich die Adresse zum Heap nicht.
//! Wird die Variable aber geändert, so kann sich auch die Adresse auf dem Heap ändern.
//!
//! ### Zu der Aufgabe
//!
//! Gegeben sind drei Funktionen:
//! - `copy_value`
//! - `move_value`
//! - `move_and_update`
//!
//! In `main` sind zwei Variablen definiert: Eine Zeichenkette und eine Zahl.
//! Schauen Sie sich an, wie diese Typen sich verhalten, wenn sie den Funktionen
//! übergeben werden und was in der Funktion passiert.
//! Ersetzen sie in den `assert_eq!`s das `todo!()` durch `true` oder `false`.
//! Sie dürfen jederzeit Zeilen mit `println!` hinzufügen, um sich die Adressen
//! anzuschauen, den bestehenden Code dürfen sie allerdings nicht verwenden.
//! Adressen sind in Rust nicht besonders stabil, es kann sein, dass die genauen Adressen von
//! Durchlauf zu Durchlauf variieren.
//! 
//! Lassen Sie sich von `&raw const my_int` nicht irritieren.
//! Das ist eine Alternative zu `&my_int`, bei der leichter auf die Adresse als Zahl zugegriffen
//! werden kann.
//! (Für die Profis: Der Code ist nicht `unsafe`, weil wir nicht dereferenzieren)
//!
#[allow(unreachable_code)]
fn main() {
    let mut my_int: i32 = 42;
    let mut my_string: String = String::from("Checking memory position");
    println!("my_int:    {:p} ({})", &my_int, my_int);
    println!("my_string: {:p} ({})", my_string.as_ptr(), my_string);

    // Stack oder Heap?
    assert_eq!(on_stack(&raw const my_int),todo!()); //TODO
    assert_eq!(on_stack(&raw const my_string),todo!()); //TODO
    assert_eq!(on_stack(my_string.as_ptr()),todo!()); //TODO
                                                      //
    let my_init_int_addr = &raw const my_int;
    let my_init_string_addr = &raw const my_string;
    let my_init_string_heap_addr = my_string.as_ptr();

    my_int = copy_value(my_int, my_init_int_addr);

    // Gleiche Adresse wie vorhin?
    assert_eq!(&raw const my_int == my_init_int_addr, todo!()); // TODO

    my_string = move_value(my_string, my_init_string_addr, my_init_string_heap_addr);
    // Gleiche Adresse wie vorhin?
    assert_eq!(my_init_string_addr == &raw const my_string, todo!()); // TODO
    // Gleiche Adresse auf dem Heap wie vorhin?
    assert_eq!(my_string.as_ptr() == my_init_string_heap_addr, todo!()); // TODO

    my_string = move_and_update(my_string, my_init_string_addr, my_init_string_heap_addr);
    // Gleiche Adresse wie vorhin?
    assert_eq!(my_init_string_addr == &raw const my_string, todo!()); // TODO
    // Gleiche Adresse auf dem Heap wie vorhin?
    assert_eq!(my_string.as_ptr() == my_init_string_heap_addr, todo!()); // TODO
    
}

#[allow(unreachable_code)]
fn copy_value(val: i32, val_addr: *const i32) -> i32 {
    // Gleiche Adresse wie in main?
    assert_eq!(&raw const val == val_addr, todo!()); // TODO
    // Stack oder Heap?
    assert_eq!(on_stack(&raw const val),todo!()); //TODO
    val * val
}

#[allow(unreachable_code)]
fn move_value(txt: String, txt_addr: *const String, txt_heap_addr: *const u8) -> String {
    // Gleiche Adresse wie in main?
    assert_eq!(&raw const txt == txt_addr, todo!()); // TODO
    assert_eq!(txt.as_ptr() == txt_heap_addr, todo!()); // TODO
    // Stack oder Heap?
    assert_eq!(on_stack(&raw const txt),todo!()); //TODO
    assert_eq!(on_stack(txt.as_ptr()),todo!()); //TODO
    txt
}

#[allow(unreachable_code)]
fn move_and_update(txt: String, txt_addr: *const String, txt_heap_addr: *const u8) -> String {
    // Gleiche Adresse wie in main?
    assert_eq!(&raw const txt == txt_addr, todo!()); // TODO
    assert_eq!(txt.as_ptr() == txt_heap_addr, todo!()); // TODO
    // Stack oder Heap?
    assert_eq!(on_stack(&raw const txt),todo!()); //TODO
    assert_eq!(on_stack(txt.as_ptr()),todo!()); //TODO
                                                //
    let txt = "Changing memory position".to_string();

    // Gleiche Adresse wie in main?
    assert_eq!(&raw const txt == txt_addr, todo!()); // TODO
    assert_eq!(txt.as_ptr() == txt_heap_addr, todo!()); // TODO
    // Stack oder Heap?
    assert_eq!(on_stack(&raw const txt),todo!()); //TODO
    assert_eq!(on_stack(txt.as_ptr()),todo!()); //TODO
    txt
}

/// Diese Funktion testet, ob eine Variable auf dem Stack liegt.
/// Sie ist nicht besonders präzise, für Übungsaufgaben reicht es, in der Praxis wäre die
/// Herangehensweise aber problematisch ...
/// Also bitte nicht nachmachen!
fn on_stack<T: ?Sized>(param: *const T) -> bool {
    let local = 0_u8;
    let local_addr = (&raw const local).addr();
    let  param_addr = param.addr();
    param_addr > local_addr
}

