use serde::{Deserialize, Serialize};
use crate::Item;

pub mod book;
pub mod movie;
pub mod newspaper;
pub mod author;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    items: Vec<Item>,
}
impl Library {
    pub fn add(&mut self, item: Item) -> &mut Self {
        self.items.push(item);
        self
    }

    // Anzahl der Items, ohne das private Feld `items` freizugeben
    pub fn len(&self) -> usize {
        self.items.len()
    }

    // Von clippy verlangt, sobald es ein öffentliches `len()` gibt
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}