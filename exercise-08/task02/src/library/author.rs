use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Author {
    name: String,
    #[serde(rename = "birthYear")]
    birth_year: u32,
}

impl Author {
    // Associated Function - Constructor for Author
    pub fn new(name: String, birth_year: u32) -> Self {
        Self { name, birth_year }
    }

    // Update field "name" for Author
    fn set_name(&mut self, new_name: &str) -> &mut Self {
        self.name = new_name.to_string();
        self
    }

    // Update field "birth_year" for Author
    fn set_birth_year(&mut self, new_birth_year: u32) -> &mut Self {
        self.birth_year = new_birth_year;
        self
    }
}