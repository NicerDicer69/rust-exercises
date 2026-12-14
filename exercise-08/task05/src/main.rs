//! # Aufgabe 05
//!
//! ## Thema
//! - Module
//! - Visibilty und Privacy
//!
//! ## Ziel
//! - Der Code kompiliert und läuft ohne panic durch.
//!
//! ## Wie teste ich meinen Code
//! ```sh
//! $ cargo check
//! $ cargo run
//! ```
//!
//! ## Hinweise
//! Der nachfolgende Code war (leicht anders redigiert) vor knapp zwei Jahren Teil der Klausur.
//! Eine Aufabe war, jene sechs Zeilen zu finden, denen ein `pub` hinzugefügt werden muss,
//! damit der Code kompiliert.
//! Es gab 3 von insgesamt 60 möglichen Punkten.
//! Zeilen, die kein `pub` brauchen, brachten keine Punkte.
//! Mit einer Entwicklungsumgebung und/oder dem Compiler ist das natürlich etwas leichter
//! herauszufinden...
//! Anstatt die Zeilen nur aufzuschreiben: Fügen Sie jenen sechs Zeilen, die ein `pub` brauchen,
//! ein `pub` hinzu.
//! Kompiliert der Code mit nur sechs zusätzlichen `pub`s, haben Sie die Aufgabe gelöst.
//! Eine kleine Hilfe: Alle `pubs` müssen innerhalb der `cave_mod` hinzugefügt werden.
//! (das ergab sich damals auch aus der Aufgabenstellung in der Klausur)
//! Noch eine kleine Hilfe: `impl <A> for <B>`-Blöcke können Sie ignorieren, da fehlt kein `pub`.
mod cave_mod {
    use std::error::Error;
    use std::fmt::{Display,Formatter,self};
    pub trait KeyholdingFirebeast {
        fn slay(self) -> Key; 
        fn spit_fire(&self) -> usize;
    }
    struct GoldCoin;
    #[derive(PartialEq)] 
    pub struct Key(i128);
    struct Dragon {
        strength: u32,
    }
    #[derive(Debug)]
    struct GameOverError;
    impl Display for GameOverError {                            
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { 
            write!(f, "Game over!") 
        }
    }
    impl Error for GameOverError {}

    pub mod story_mod {

        use super::*;

        struct Chest {
            keycode: Key,
            coins: Vec<GoldCoin>,
            contents: usize,
        }

        impl Chest {
            pub fn new() -> Self {
                Self {
                    keycode: Key(0x42bf5a24c69a5fabc501408),
                    coins: vec![GoldCoin, GoldCoin, GoldCoin],
                    contents: 3
                }
            }
        }

        impl KeyholdingFirebeast for Dragon {
            fn slay(self) -> Key {
            Key(0x42bf5a24c69a5fabc501408) 
        }
            fn spit_fire(&self) -> usize {
                4 * self.strength as usize
            }
        }

        impl Chest {
            fn open(self, key: Key) -> Option<Vec<GoldCoin>> {
                if key == self.keycode {
                    println!("Chest opened! {} coins inside", self.contents);
                    Some(self.coins)
                } else {
                    println!("Sorry, wrong key");
                    None
                }
            }
        }
        fn story(
            dragon: impl KeyholdingFirebeast,
            chest: Chest,
            health: u64,
        ) -> Result<Option<Vec<GoldCoin>>, GameOverError> {
            if dragon.spit_fire() as u64 > health {
                return Err(GameOverError);
            }
            let key = dragon.slay(); 
            Ok(chest.open(key))
        }
    }
}

fn main() -> Result<(), cave_mod::GameOverError> {
    use cave_mod::story_mod;
    use cave_mod::Dragon;
    let dragon = Dragon {
        strength: 5,
    };
    let chest = story_mod::Chest::new();
    let res = story_mod::story(dragon, chest, 40);
    match res {
        Ok(maybe_coins) => {
            if let Some(_coins) = maybe_coins {
                println!("You found a chest with coins! Congrats");
            } else {
                println!("This was the wrong dragon, traveller!");
            }
        }
        Err(err) => return Err(err),
    }
    Ok(())
}
