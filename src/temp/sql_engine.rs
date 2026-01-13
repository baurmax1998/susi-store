use std::collections::HashMap;

type Row = HashMap<String, String>;

#[derive(Clone, Debug)]
pub struct Table {
    rows: Vec<Row>,
}

impl Table {
    pub fn new() -> Self {
        Table { rows: Vec::new() }
    }

    pub fn push(&mut self, row: Row) {
        self.rows.push(row);
    }

    // filter-Methode
    pub fn filter<F>(&self, f: F) -> Self
    where
        F: Fn(&Row) -> bool,
    {
        Table {
            rows: self.rows.iter().filter(|r| f(r)).cloned().collect(),
        }
    }

    // select-Methode
    pub fn select(&self, columns: &[&str]) -> Self {
        Table {
            rows: self
                .rows
                .iter()
                .map(|row| {
                    columns
                        .iter()
                        .filter_map(|&col| row.get(col).map(|v| (col.to_string(), v.clone())))
                        .collect()
                })
                .collect(),
        }
    }

    // Hilfsmethode, um alle Rows zu sehen (z.B. für Tests)
    pub fn all(&self) -> &Vec<Row> {
        &self.rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_query() {
        let mut table = Table::new();

        table.push(
            [("name", "Alice"), ("age", "35")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        );
        table.push(
            [("name", "Bob"), ("age", "25")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        );

        let results = table
            .filter(|row| row.get("age").unwrap().parse::<i32>().unwrap() > 30)
            .select(&["name", "age"]);

        assert_eq!(results.all().len(), 1);
        assert_eq!(results.all()[0]["name"], "Alice");
    }
}
