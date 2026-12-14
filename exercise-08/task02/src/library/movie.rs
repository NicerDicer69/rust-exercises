use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Movie {
    title: String,
    year: u32,
}

impl Movie {
    // Associated Function - Constructor for Movie
    pub fn new(title: String, year: u32) -> Self {
        Self { title, year }
    }

    // Update field "title" for Movie
    fn set_title(&mut self, new_title: &str) -> &mut Self {
        self.title = new_title.to_string();
        self
    }

    // Update field "year" for Movie
    fn set_year(&mut self, new_year: u32) -> &mut Self {
        self.year = new_year;
        self
    }
}