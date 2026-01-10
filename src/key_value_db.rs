use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct Database {
    data: HashMap<String, String>,
}

impl Database {
    pub(crate) fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: String) {
        self.data.insert(key, value);
        std::fs::write("db.json", serde_json::to_string(&self.data).unwrap()).unwrap();
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }
}
