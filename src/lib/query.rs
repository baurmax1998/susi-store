use crate::storage::{Row, Storage};

pub enum Expr {
    Eq(String, String),
    Gt(String, i64),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}

pub struct Query {
    pub table: String,
    pub filter: Option<Expr>,
    pub select: Vec<String>,
    pub include_metadata: bool,
}

impl Query {
    pub fn execute(&self, storage: &Storage) -> Vec<Row> {
        let mut results = Vec::new();

        // Get table from storage
        if let Some(table) = storage.tables.get(&self.table) {
            // Iterate through all rows in the table
            for (id, row) in table.rows.iter() {
                // Apply filter if present
                let matches_filter = self.evaluate_filter(&self.filter, row);

                if matches_filter {
                    // Project selected columns
                    let mut result_row = if self.select.is_empty() {
                        row.clone()
                    } else {
                        let mut projected = Row::new();
                        for col in &self.select {
                            if let Some(val) = row.attr.get(col) {
                                projected.attr.insert(col.clone(), val.clone());
                            }
                        }
                        projected
                    };

                    // Add metadata fields if requested
                    if self.include_metadata {
                        result_row.attr.insert("_id".to_string(), id.to_string());
                        result_row.attr.insert("_version".to_string(), storage.version.to_string());
                    }

                    results.push(result_row);
                }
            }
        }

        results
    }

    fn evaluate_filter(&self, filter: &Option<Expr>, row: &Row) -> bool {
        match filter {
            None => true,
            Some(expr) => self.evaluate_expr(expr, row),
        }
    }

    fn evaluate_expr(&self, expr: &Expr, row: &Row) -> bool {
        match expr {
            Expr::Eq(field, value) => {
                row.attr.get(field).map(|v| v == value).unwrap_or(false)
            }
            Expr::Gt(field, value) => {
                row.attr.get(field)
                    .and_then(|v| v.parse::<i64>().ok())
                    .map(|v| v > *value)
                    .unwrap_or(false)
            }
            Expr::And(left, right) => {
                self.evaluate_expr(left, row) && self.evaluate_expr(right, row)
            }
            Expr::Or(left, right) => {
                self.evaluate_expr(left, row) || self.evaluate_expr(right, row)
            }
        }
    }
}
