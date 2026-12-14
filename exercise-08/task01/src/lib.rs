//! # Aufgabe 01
//!
//! ## Thema
//! - Enums und ihre Determinanten
//! - Tuple Structs
//! - Konstruktion und Zugriffe auf Structs (Wiederholung)
//!
//! ## Ziel
//! - Der Code kompiliert und alle Tests werden bestanden
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo test
//! ```
//!
//! ## Hinweise
//! Sind in einem Enum alle Vairanten "Unit-like", also ohne innere Werte, können Sie die
//! Zahlenwerte, die diesen Vairanten zugeordnet sind, selbst setzten.
//! Diese Zahlenwerte werden *Determinanten* genannt. Mehr Details finden sie in der Referenz:
//! https://doc.rust-lang.org/reference/items/enumerations.html#r-items.enum.discriminant
//!
//! In unserem Beispiel haben wir ein Struct, dessen eines Feld ein Enum mit "Unit-like" Varianten
//! ist.
//! Die VariantenVairanten haben schon feste Werte, bitte nicht verändern.

/// Größen von französischen Weinflaschen und das dazugehörige Volumen in Millilitern
/// Alle Bezeichungen für Flaschen größer als Magnum sind die Namen alttestamentarischer Könige
/// (das ist wirklich so)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum BottleSize {
    Piccolo = 200,
    Demi = 375,
    Bouteille = 750,
    Magnum = 1500,
    Jeroboam = 3000,
    Rehoboam = 4500,
    Mathusalem = 6000,
    Salmanazar = 9000,
    Balthazar = 12000,
    Nabuchodonosor = 15000,
    Salomon = 18000,
}

#[derive(Debug, Clone)]
#[allow(unused)]
pub struct WineBottle {
    winery: String,
    year: u32,
    size: BottleSize,
}

/// Tuple Struct, damit wir Methoden definieren können
pub struct WineCellar(Vec<WineBottle>);

impl BottleSize {

    /// Fügen Sie eine Methode hinzu, die `true` zurückgibt, wenn die
    /// Größe größer als die einer Standardflasche (750ml) ist
    /// In diesem Beispiel können Sie die Enum-Varianten vergleichen als
    /// wären es die entsprechenden Zahlen
    /// (wie das funktioniert, sehen wir später):
    /// ```
    /// # use task01::BottleSize;
    /// let a = BottleSize::Magnum;
    /// let b = a > BottleSize::Demi;
    /// assert!(b)
    /// ```
    /// Welche Art von `self` müssen Sie verwenden?
    pub fn is_big(&self) -> bool {
        if *self > BottleSize::Bouteille{
            true
        } else {
            false
        }
    }
}

impl WineBottle {
    /// Fügen Sie einen Konstruktor für `WineBottle` hinzu, der aus Parametern
    /// für `winery`, `year` und `size` eine WineBottle erstellt
    pub fn new(winery: String, jahr: u32, groesse: BottleSize) -> Self {
        Self {
            winery: winery,
            year: jahr,
            size: groesse,
        }
    }

    /// Fügen Sie einen Konstruktor hinzu, der aus Parametern für `winery` und `year`
    /// eine `WineBottle` in Standardgröße (Bouteille/750ml) erzeugt
    pub fn standard(winery: String, jahr: u32) -> Self
    {
        Self {
            winery: winery,
            year: jahr,
            size: BottleSize::Bouteille,
        }
    }

    /// Welch
    /// Fügen Sie eine Methode hinzu, die `true` zurückgibt
    /// wenn der Wein von 2016 oder früher stammt
    /// Welche Art von `self` müssen Sie verwenden?
    pub fn is_old(&self) -> bool {
        self.year <= 2016
    }
}

//pub struct WineCellar(Vec<WineBottle>);
impl WineCellar {
    
    /// Fügen Sie einen Konstruktor hinzu, der einen leeren Weinkeller initialisiert
    pub fn new() -> Self {
        Self(Vec::new())
    }

    /// Fügen Sie eine Methode hinzu, welche eine Flasche zum Keller hinzufügt
    /// Welche Art von `self` müssen Sie verwenden?
    /// Hinweis: Denken Sie an die Methode `push` eines `Vec`s
    pub fn add_bottle(&mut self , bottle: WineBottle) {
            self.0.push(bottle);
    }

    /// Fügen Sie eine Methode hinzu, welche das Gesamtvolumen an Wein in einem Weinkeller
    /// zurückgibt
    /// Hier müssen Sie das Enum casten.
    /// Welche Art von `self` müssen Sie verwenden?
    pub fn volume(&self) -> u32 {
        let mut summe:u32 = 0;
        for bottle in &self.0 {
            summe += bottle.size as u32;
        }
        summe
    }

    /// Fügen Sie eine Methode hinzu, welche einen Vec zurückgibt, der alle "alten"
    /// (2016 oder früher) Flaschen eines Weinkellers enthält.
    /// Sie müssen die Flaschen dabei mit `clone` duplizieren, der ursprüngliche Weinkeller soll
    /// erhalten bleiben
    /// Welche Art von `self` müssen Sie verwenden?
    pub fn old_bottles(&self) -> Vec<WineBottle> {
        let mut vec = Vec::new();
        for bottle in &self.0 {
            if bottle.is_old(){
                vec.push(bottle.clone());
            }
        }
        vec
    }


    /// Fügen Sie eine Methode hinzu, welche `true` zurückgibt, wenn der Inhalt der Flaschen,
    /// die größer als Standardgröße (750ml) sind, den Inhalt der Flaschen, die Standardgröße
    /// oder kleiner sind, überschreitet
    /// Hier müssen Sie das Enum casten.
    /// Welche Art von `self` müssen Sie verwenden?
    pub fn bigger_than_normal(&self) -> bool {
        let mut big_bootle_inhalt:u32 = 0;
        let mut little_bootle_inhalt:u32 = 0;
        for bottle in &self.0 {
            if bottle.size.is_big(){
                big_bootle_inhalt+= bottle.size as u32;
            }
            else {
                little_bootle_inhalt += bottle.size as u32;
            }
        }
        big_bootle_inhalt > little_bootle_inhalt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn methods_borrow_their_receivers() {
        // Check the signatures directly: a call on BottleSize could silently copy it.
        let _: fn(&BottleSize) -> bool = BottleSize::is_big;
        let _: fn(&WineBottle) -> bool = WineBottle::is_old;
        let _: fn(&mut WineCellar, WineBottle) = WineCellar::add_bottle;
        let _: fn(&WineCellar) -> u32 = WineCellar::volume;
        let _: fn(&WineCellar) -> Vec<WineBottle> = WineCellar::old_bottles;
        let _: fn(&WineCellar) -> bool = WineCellar::bigger_than_normal;
    }

    #[test]
    fn bottle_sizes_have_expected_volumes_and_classification() {
        for (size, milliliters) in [
            (BottleSize::Piccolo, 200),
            (BottleSize::Demi, 375),
            (BottleSize::Bouteille, 750),
            (BottleSize::Magnum, 1500),
            (BottleSize::Jeroboam, 3000),
            (BottleSize::Rehoboam, 4500),
            (BottleSize::Mathusalem, 6000),
            (BottleSize::Salmanazar, 9000),
            (BottleSize::Balthazar, 12000),
            (BottleSize::Nabuchodonosor, 15000),
            (BottleSize::Salomon, 18000),
        ] {
            assert_eq!(size as u32, milliliters, "{size:?}");
            assert_eq!(size.is_big(), milliliters > 750, "{size:?}");
        }
    }

    #[test]
    fn wine_bottle_constructors_set_fields_and_respect_age_cutoff() {
        let bottle = WineBottle::new("Weingut A".into(), 2016, BottleSize::Magnum);
        assert_eq!(bottle.winery, "Weingut A");
        assert_eq!(bottle.year, 2016);
        assert_eq!(bottle.size, BottleSize::Magnum);
        assert!(bottle.is_old());

        let standard = WineBottle::standard("Weingut B".into(), 2017);
        assert_eq!(standard.winery, "Weingut B");
        assert_eq!(standard.year, 2017);
        assert_eq!(standard.size, BottleSize::Bouteille);
        assert!(!standard.is_old());
    }

    #[test]
    fn cellar_compares_total_volume_by_bottle_size() {
        let mut cellar = WineCellar::new();
        assert_eq!(cellar.volume(), 0);
        assert!(!cellar.bigger_than_normal());

        cellar.add_bottle(WineBottle::standard("Weingut A".into(), 2016));
        cellar.add_bottle(WineBottle::new("Weingut A".into(), 2016, BottleSize::Magnum));
        assert_eq!(cellar.volume(), 2250);
        assert!(cellar.bigger_than_normal());

        cellar.add_bottle(WineBottle::standard("Weingut A".into(), 2016));
        assert_eq!(cellar.volume(), 3000);
        assert!(!cellar.bigger_than_normal());

        cellar.add_bottle(WineBottle::new("Weingut A".into(), 2016, BottleSize::Piccolo));
        assert_eq!(cellar.volume(), 3200);
        assert!(!cellar.bigger_than_normal());
    }

    #[test]
    fn old_bottles_returns_owned_copies_and_preserves_cellar() {
        let mut cellar = WineCellar::new();
        assert!(cellar.old_bottles().is_empty());
        cellar.add_bottle(WineBottle::standard("Weingut A".into(), 2015));
        cellar.add_bottle(WineBottle::standard("Weingut B".into(), 2017));
        cellar.add_bottle(WineBottle::new("Weingut C".into(), 2016, BottleSize::Magnum));

        let mut old = cellar.old_bottles();
        let fields: Vec<_> = old
            .iter()
            .map(|bottle| (bottle.winery.as_str(), bottle.year, bottle.size))
            .collect();
        assert_eq!(
            fields,
            [
                ("Weingut A", 2015, BottleSize::Bouteille),
                ("Weingut C", 2016, BottleSize::Magnum),
            ]
        );

        old[0].winery.clear();
        assert_eq!(cellar.old_bottles()[0].winery, "Weingut A");
        assert_eq!(cellar.volume(), 3000);
    }
}
