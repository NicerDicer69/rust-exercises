use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Newspaper {
    title: String,
    date: String,
}
impl Newspaper {
    // Associated Function - Constructor for Newspaper
    pub fn new(title: String, date: String) -> Self {
        Self { title, date }
    }

    // Update field "title" for Newspaper
    fn set_title(&mut self, new_title: &str) -> &mut Self {
        self.title = new_title.to_string();
        self
    }

    // Update field "date" for Newspaper
    fn set_date(&mut self, new_date: &str) -> &mut Self {
        self.date = new_date.to_string();
        self
    }
}
