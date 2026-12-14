//! # Aufgabe 03
//!
//! ## Thema
//! - Eigene Datentypen definieren und verarbeiten
//! - impl: Constructors, Funktionen, Methoden
//!
//! ## Ziel
//! - Der Code kompiliert, alle Ausgaben sind korrekt und erwartbar
//! - Verständnis für das Arbeiten mit struct und impl erweitern
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//!
//! ## Teilaufgaben
//!
//! ### 1) Datentypen
//! Wandeln Sie die `tuple`-Typen in `structs` um.
//! - Verwenden Sie aussagekräftige Namen (`Author`, `Book`)
//! - Geben Sie den Datenfeldern sinnvolle Namen und korrekte Typen
//!
//! Initialisieren Sie Ihre ersten Datentypen und geben Sie diese aus (pretty-print)
//! ```json
//! (
//!     "The Da Vinci Code",
//!     2003,
//!     (
//!         "Dan Brown",
//!         1964,
//!     ),
//! )
//! ```
//!
//! ### 2) Konstruktor-Funktion
//! Führen Sie Funktionskonstruktoren für Ihre Datentypen ein (fn create_author() bspw.).
//! Ersetzen Sie Ihre aktuelle Initialisierung der Structs mit Funktionsaufrufen.
//! - Ist es möglich, dem `Book`-Konstruktor einen `Author` als Typ zu übergeben?
//! Geben Sie Ihr Ergebnis zur Kontrolle aus (pretty-print).
//!
//! ### 3) impl: Associated function
//! Wandeln Sie die Funktionskonstruktoren in associated functions des jeweiligen Datentyps um.
//! - Beachten Sie dabei die Unterschiede zwischen `Self` und `self`
//! Geben Sie Ihr Ergebnis zur Kontrolle aus (pretty-print) - passt alles weiterhin?
//!
//! ### 4) Anpassen der Datenfelder
//! Erweitern Sie beide Datentypen so, dass die Daten der Felder über Methoden verändert werden können.
//! - Schreiben Sie Setter-Methoden
//! - Testen Sie die Implementierungen, indem Sie die Methoden mit neuen Werten aufrufen (bspw. Erscheinungsjahr vom Buch)
//! Geben Sie die veränderte Instanz aus und prüfen Sie die Ausgabe (pretty-print).
//!
//! ### 5) Wiederverwenden von Daten (nur wenn Sie das schon können)
//! Erstellen Sie eine zweite `Book`-Instanz von Dan Brown.
//! - Verwenden Sie den bereits bestehenden `Author`, erstellen Sie keinen neuen Datentyp
//! Geben Sie das Ergebnis zur Kontrolle aus (pretty-print)
//!
//! ### 6) Erweitern des Programmes
//! Erweitern Sie Ihr Programm bzw. den Datenbestand so, dass am Ende ein Set über alle sechs Bücher der Serie "Robert Langdon" vorliegt
//! - Zum Einlesen der Daten ist eine `loop` inkl. Abbruchbedingung erforderlich
//! - Nutzen Sie die beiden Helferfunktionen `read_string()` und `read_uint()`
//! Zur Vereinfachung können Sie die `Author`-Instanz vorher erstellen (mus nicht eingelesen werden) und wiederverwenden.
//! - Theoretische Frage für Sie: Könnten wir auch einfach nur die Reference auf `Author` nutzen, anstatt für jedes `Book` zu duplizieren?
//! Geben Sie am Ende das Set der Daten aus (pretty-print; Empfehlung: `Vec` nutzen).
//! ```rust
//! let mut books = Vec::new();
//! ```

use std::io;

#[derive(Debug)]
struct Author {
    name: String,
    year_born: u32,
}
#[derive(Debug)]
struct Book {
    title: String,
    release_year: u32,
    author: Author,
}

#[derive(Debug)]
struct Newspaper {
    title: String,
    date: String,
}

#[derive(Debug)]
struct Magazine {
    title: String,
    issue: u32,
}
impl Author {
    fn new(name: &str, year_born: u32) -> Self {
        Self {
            name: String::from(name),
            year_born}
    }
    fn change_author(&mut self, name: &str) {
        self.name = String::from(name);
    }

    fn change_author_complicated(&mut self, name: String) {
        self.name = name;
    }

    fn change_year(&mut self, year: u32) {
        self.year_born = year;
    }
}

impl Book {
    fn new(title: String, release_year: u32, author: Author) -> Self {
        Self{title: String::from(title), release_year, author }
    }
}

impl Newspaper {
    fn new(title: &str, date: &str) -> Self {
        Self {
            title: String::from(title),
            date: date.to_string(),
    }
}
}
impl Magazine {
    fn new(title: &str, issue: u32) -> Self {
        Self{
            title: String::from(title),
            issue,
        }
    }
}
#[derive(Debug)]
enum Medium{
    Book(Book),
    Newspaper(Newspaper),
    Magazine(Magazine),
}

impl Medium {
    fn title(&self) -> &str {
        match self {
            Medium::Book(book) => &book.title,
            Medium::Newspaper(newspaper) => &newspaper.title,
            Medium::Magazine(magazine) => &magazine.title,
        }
    }
        fn describe(&self) -> String {
            match self {
                Medium::Book(b) => format!("Buch: {} ({}) von {}", b.title, b.release_year, b.author.name),
                Medium::Newspaper(n) => format!("Zeitung: {} vom {}", n.title, n.date),
                Medium::Magazine(m) => format!("Zeitschrift: {} Nr. {}", m.title, m.issue),
            }
        }

    }

fn main() {
    let author = Author::new("Dan Brown", 1964);
    let book = Book::new(String::from("The Da Vinci Code"), 2003, author);
    let paper = Newspaper::new("Daily", "2026");
    let magazine = Magazine::new("c't", 24);

    let mut library: Vec<Medium> = Vec::new();
    library.push(Medium::Book(book));
    library.push(Medium::Newspaper(paper));
    library.push(Medium::Magazine(magazine));

    for item in &library {
        println!("{}", item.describe());
    }
    println!("{:#?}", library);
}

// Helper: Reads stdio input and returns String
fn read_string() -> String {
    let mut buffer = String::new();
    let _ = io::stdin().read_line(&mut buffer);
    buffer.trim().to_string()
}

// Helper: Reads stdio input and returns u16
fn read_uint() -> u16 {
    let mut buffer = String::new();
    let _ = io::stdin().read_line(&mut buffer);
    buffer.trim().parse::<u16>().unwrap()
}

