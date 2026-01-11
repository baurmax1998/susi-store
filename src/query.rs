use crate::storage::{Row, Storage};

pub enum Expr {
    Eq(String, String),
    Gt(String, i64),
}

pub struct Query {
    pub table: String,
    pub filter: Option<Expr>,
    pub select: Vec<String>,
}

impl Query {
    pub fn execute(&self, storage: &Storage) -> Vec<Row>;
}
