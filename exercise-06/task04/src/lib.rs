//! # Aufgabe 3
//!
//! ## Themen:
//! - Methoden
//! - Assozierte Funktionen
//! - Methoden auf `self`, `&self` und `&mut self`
//!
//! ## Ziel:
//! - Der Code kompiliert und alle Tests werden bestanden
//!
//! ## Wie überprüfe ich meinen Code:
//! ```sh
//! cargo check
//! cargo test
//! ```
//!
//! ## Hinweise
//! 
//! In dieser Aufgabe müssen Sie Methoden und Assozierte Funktionen
//! auf ein Struct implementieren. Die Signaturen müssen Sie selber
//! schreiben.
//! Die Tests prüfen, ob Sie die "richtige" Signatur gewählt haben.
//! Sollten also die Tests nicht kompilieren, müssen Sie die Signaturen
//! ändern. Relevant ist nur die Art von `self`, verschiedene
//! Integer-Typen sollten funktionieren.

struct Vault {
    gold: u32,
    silver: u32,
    bank_account_balance: i32,
}

struct DragonVault {
    gold: u32,
}

impl Vault {
    
    /// Diese assozierte Funktion soll einen leeren Vault zurückgeben
    pub fn empty() -> Self{
        Self {
            gold: 0,
            silver: 0,
            bank_account_balance: 0,
        }

    }


    /// Diese assozierte Funktion soll aus Eingabewerten für Gold, Silber
    /// und dem Kontostand einen Vault erzeugen
    pub fn new(gold: u32, silver: u32, bank_account_balance: i32) -> Self{
        Self {
            gold,
            silver,
            bank_account_balance,
        }
    }

    /// Diese Methode soll zwei Unsigned-Integer-Parameter für den Gold-
    /// und Silberpreis annehmen und den Gesamtwert des Vaults zurückgeben
    /// Sie werden unsigned Integer in signed Integer umwandeln müssen
    pub fn value(&self, gold: i32, silver:i32) -> i32{
        let gold_value = self.gold as i32 * gold as i32;
        let silver_value = self.silver as i32 * silver as i32;

        gold_value + silver_value + self.bank_account_balance
    }

    /// Diese Methode nimmt einen Goldpreis als Unsigned-Integer-Parameter,
    /// verkauft alles Gold und schreibt den Erlös dem Kontostand gut.
    /// Sie werden unsigned Integer in signed Integer umwandeln müssen.
    ///
    /// gold auf null bringen, wert von gold angegeben und das aufs konto übertragen somit 2 sachen ändern
    pub fn sell_gold(&mut self, gold_wert:u32){
        self.bank_account_balance += self.gold as i32 * gold_wert as i32;
        self.gold = 0;

    }

    /// Diese Methode wandelt einen `Vault` in einen `DragonVault` um, indem
    /// - Silber sich 1:1 in Gold verwandelt (Drachen können zaubern)
    /// - Der Kontostand sich in Luft auflöst (Drachen kümmern sich nicht um Banken)
    pub fn dragon_takeover(self) -> DragonVault{
        DragonVault {
            gold: self.silver + self.gold,
        }

    }

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_vault_has_zero_in_every_field() {
        let vault = Vault::empty();

        assert_eq!(vault.gold, 0);
        assert_eq!(vault.silver, 0);
        assert_eq!(vault.bank_account_balance, 0);
    }

    #[test]
    fn new_vault_stores_each_input() {
        let vault = Vault::new(4, 7, -3);

        assert_eq!(vault.gold, 4);
        assert_eq!(vault.silver, 7);
        assert_eq!(vault.bank_account_balance, -3);
    }

    // Function pointer types check the exact receiver while inferring integer types.
    #[test]
    fn value_adds_the_metal_values_and_account_balance() {
        let value: fn(&Vault, _, _) -> _ = Vault::value;
        let vault = Vault::new(4, 7, -3);

        assert_eq!(value(&vault, 5, 2), 31);
        assert_eq!(value(&vault, 0, 0), -3);
    }

    #[test]
    fn sell_gold_credits_the_proceeds_and_preserves_silver() {
        let sell_gold: fn(&mut Vault, _) = Vault::sell_gold;
        let mut vault = Vault::new(4, 7, -3);

        sell_gold(&mut vault, 5);

        assert_eq!(vault.gold, 0);
        assert_eq!(vault.silver, 7);
        assert_eq!(vault.bank_account_balance, 17);

        sell_gold(&mut vault, 9);
        assert_eq!(vault.bank_account_balance, 17);
    }

    #[test]
    fn dragon_takeover_combines_the_metals_and_discards_the_balance() {
        let dragon_takeover: fn(Vault) -> DragonVault = Vault::dragon_takeover;
        let vault = Vault::new(4, 7, 13);

        assert_eq!(dragon_takeover(vault).gold, 11);
    }
}
