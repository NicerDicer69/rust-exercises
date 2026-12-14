use serde::{Deserialize, Serialize};
use crate::library::author::Author;
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    title: String,
    year: u32,
    author: Author,
}
impl Book {
    // Associated Function - Constructor for Book
    pub fn new(title: String, year: u32, author: Author) -> Self {
        Self {
            title,
            year,
            author,
        }
    }

    // Update field "title" for Book
    fn set_title(&mut self, new_title: &str) -> &mut Self {
        self.title = new_title.to_string();
        self
    }

    // Update field "year" for Book
    fn set_year(&mut self, new_year: u32) -> &mut Self {
        self.year = new_year;
        self
    }

    // Update field "author" for Book
    fn set_author(&mut self, new_author: Author) -> &mut Self {
        self.author = new_author;
        self
    }
}