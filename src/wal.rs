use std::fs::File;
use serde::{Deserialize, Serialize};
use crate::storage::Row;

pub type Lsn = u64;

#[derive(Serialize, Deserialize)]
pub enum WalRecord {
    Insert { table: String, row: Row },
    Delete { table: String, key: String },
}

pub struct Wal {
    file: File,
    next_lsn: Lsn,
}

impl Wal {
    pub fn append(&mut self, rec: WalRecord) -> std::io::Result<Lsn>;
    // pub fn replay<F>(&self, apply: F) -> std::io::Result<()>
    // where F: FnMut(WalRecord);
    // pub fn reset(&mut self) -> std::io::Result<()>;
}
