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
    pub fn execute(&self, storage: &Storage) -> Vec<Row> {
        let mut results = Vec::new();

        // Get table from storage
        if let Some(table) = storage.tables.get(&self.table) {
            // Iterate through all rows in the table
            for (_id, row) in table.rows.iter() {
                // Apply filter if present
                let matches_filter = match &self.filter {
                    None => true,
                    Some(Expr::Eq(field, value)) => {
                        row.attr.get(field).map(|v| v == value).unwrap_or(false)
                    }
                    Some(Expr::Gt(field, value)) => {
                        row.attr.get(field)
                            .and_then(|v| v.parse::<i64>().ok())
                            .map(|v| v > *value)
                            .unwrap_or(false)
                    }
                };

                if matches_filter {
                    // Project selected columns
                    if self.select.is_empty() {
                        results.push(row.clone());
                    } else {
                        let mut projected = Row::new();
                        for col in &self.select {
                            if let Some(val) = row.attr.get(col) {
                                projected.attr.insert(col.clone(), val.clone());
                            }
                        }
                        results.push(projected);
                    }
                }
            }
        }

        results
    }
}
