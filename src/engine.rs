use crate::query::Query;
use crate::storage::{Row, Storage};
use crate::wal::Wal;

pub struct Engine {
    wal: Wal,
    storage: Storage,
}

impl Engine {
    pub fn open() -> std::io::Result<Self>;

    pub fn insert(&mut self, table: &str, row: Row) -> std::io::Result<()>;
    pub fn put(&mut self, table: &str, row: Row) -> std::io::Result<()>;
    pub fn patch(&mut self, table: &str, row: Row) -> std::io::Result<()>;
    pub fn del(&mut self, table: &str, key: &str) -> std::io::Result<()>;

    pub fn query(&self, q: Query) -> Vec<Row>;

    pub fn snapshot(&mut self) -> std::io::Result<()>;
}