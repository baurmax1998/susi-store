use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type Attr = HashMap<String, String>;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Row {
    pub attr: Attr,
}

impl Row {
    pub fn new() -> Self {
        Row {
            attr: HashMap::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Table {
    pub rows: HashMap<i64, Row>,
}

impl Table {
    pub fn new() -> Self {
        Table {
            rows: HashMap::new(),
        }
    }


    pub fn put(&mut self, id: i64, row: Row) {
        self.rows.insert(id, row);
    }
    pub fn patch(&mut self, id: i64, row: Row) {
        let option = self.rows.get_mut(&id);
        match option {
            None => {self.put(id, row);},
            Some(curr_row) => {
                curr_row.attr.extend(row.attr.clone());
            }
        }
    }

    pub fn del(&mut self, id: i64) {
        self.rows.remove(&id);
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Storage {
    pub tables: HashMap<String, Table>,
}

impl Storage {
    pub fn new() -> Self {
        Storage {
            tables: HashMap::new(),
        }
    }

    pub fn put(&mut self, table: &str, id: i64, row: Row) {
        self.tables.entry(table.to_string())
            .or_insert_with(Table::new)
            .put(id, row);
    }

    pub fn patch(&mut self, table: &str, id: i64, row: Row) {
        self.tables.entry(table.to_string())
            .or_insert_with(Table::new)
            .patch(id, row);
    }

    pub fn del(&mut self, table: &str, id: i64) {
        if let Some(table) = self.tables.get_mut(table) {
            table.del(id);
        }
    }

    pub fn snapshot(&self, path: &str) -> std::io::Result<()> {
        std::fs::write(path, serde_json::to_string(&self.tables).unwrap())?;
        Ok(())
    }

    pub fn load_snapshot(&mut self, path: &str) -> std::io::Result<()> {
        let content = std::fs::read_to_string(path)?;
        self.tables = serde_json::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(())
    }
}
