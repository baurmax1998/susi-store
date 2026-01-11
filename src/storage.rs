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
    pub rows: HashMap<i64, Row>,
}

impl Table {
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

#[derive(Serialize, Deserialize)]
pub struct Storage {
    pub tables: HashMap<String, Table>,
}

impl Storage {
    pub fn put(&mut self, table: &str, id: i64, row: Row) {
        self.tables.get_mut(table).unwrap().put(id, row);
        std::fs::write("db.json", serde_json::to_string(&self.tables).unwrap()).unwrap();
    }
    pub fn patch(&mut self, table: &str, id: i64, row: Row) {
        self.tables.get_mut(table).unwrap().patch(id, row);
        std::fs::write("db.json", serde_json::to_string(&self.tables).unwrap()).unwrap();
    }
    pub fn del(&mut self, table: &str, id: i64){
        self.tables.get_mut(table).unwrap().del(id);
        std::fs::write("db.json", serde_json::to_string(&self.tables).unwrap()).unwrap();
    }

    // pub fn apply_wal(&mut self, rec: WalRecord);
    //
    // pub fn snapshot(&self) -> std::io::Result<()>;
    // pub fn load_snapshot(&mut self) -> std::io::Result<()>;
}
