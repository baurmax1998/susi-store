use crate::wal::WalRecord;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type Attr = HashMap<String, String>;

#[derive(Serialize, Deserialize)]
pub struct Row {
    attr: Attr,
}

#[derive(Serialize, Deserialize)]
pub struct Table {
    rows: HashMap<i64, Row>,
}

#[derive(Serialize, Deserialize)]
pub struct Storage {
    tables: HashMap<String, Table>,
}

impl Storage {
    pub fn put(&mut self, table: &str, id: i64, row: Row) {
        self.tables.get(table).unwrap().rows.insert(id, row);
        std::fs::write("db.json", serde_json::to_string(&self.tables).unwrap()).unwrap();
    }
    pub fn patch(&mut self, table: &str, row: Row);
    pub fn del(&mut self, table: &str, key: &str);

    // pub fn apply_wal(&mut self, rec: WalRecord);
    //
    // pub fn snapshot(&self) -> std::io::Result<()>;
    // pub fn load_snapshot(&mut self) -> std::io::Result<()>;
}
