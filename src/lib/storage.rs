use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub type Attr = HashMap<String, String>;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Operation {
    Insert,
    Update,
    Delete,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DeltaRecord {
    pub table: String,
    pub id: i64,
    pub op: Operation,
    pub version: u64,
    pub timestamp: u64,
    pub data: Attr,
}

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
    pub deltas: Vec<DeltaRecord>,
    version: u64,
}

impl Storage {
    pub fn new() -> Self {
        Storage {
            tables: HashMap::new(),
            deltas: Vec::new(),
            version: 0,
        }
    }

    fn get_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64
    }

    pub fn put(&mut self, table: &str, id: i64, row: Row) {
        self.version += 1;

        // Record delta
        let delta = DeltaRecord {
            table: table.to_string(),
            id,
            op: Operation::Insert,
            version: self.version,
            timestamp: Self::get_timestamp(),
            data: row.attr.clone(),
        };
        self.deltas.push(delta);

        // Update storage
        self.tables.entry(table.to_string())
            .or_insert_with(Table::new)
            .put(id, row);
    }

    pub fn patch(&mut self, table: &str, id: i64, row: Row) {
        self.version += 1;

        // Record delta
        let delta = DeltaRecord {
            table: table.to_string(),
            id,
            op: Operation::Update,
            version: self.version,
            timestamp: Self::get_timestamp(),
            data: row.attr.clone(),
        };
        self.deltas.push(delta);

        // Update storage
        self.tables.entry(table.to_string())
            .or_insert_with(Table::new)
            .patch(id, row);
    }

    pub fn del(&mut self, table: &str, id: i64) {
        self.version += 1;

        // Record delta
        let delta = DeltaRecord {
            table: table.to_string(),
            id,
            op: Operation::Delete,
            version: self.version,
            timestamp: Self::get_timestamp(),
            data: HashMap::new(),
        };
        self.deltas.push(delta);

        // Update storage
        if let Some(table) = self.tables.get_mut(table) {
            table.del(id);
        }
    }

    pub fn clear_deltas(&mut self) {
        self.deltas.clear();
    }

    pub fn write_deltas(&self, delta_filename: &str, parent_dir: &str) -> std::io::Result<()> {
        use std::collections::BTreeSet;
        use std::path::Path;

        if self.deltas.is_empty() {
            return Ok(());
        }

        let parent = Path::new(parent_dir);
        let csv_path = parent.join(delta_filename);

        let mut wtr = csv::Writer::from_path(&csv_path)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        // Collect all unique data columns across all deltas
        let mut all_data_columns = BTreeSet::new();
        for delta in &self.deltas {
            for key in delta.data.keys() {
                all_data_columns.insert(key.clone());
            }
        }

        // Write header: table, id, op, version, timestamp, + all data columns
        let mut header = vec![
            "table".to_string(),
            "id".to_string(),
            "op".to_string(),
            "version".to_string(),
            "timestamp".to_string(),
        ];
        header.extend(all_data_columns.iter().cloned());
        wtr.write_record(&header)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        // Write each delta
        for delta in &self.deltas {
            let op_str = match delta.op {
                Operation::Insert => "insert",
                Operation::Update => "update",
                Operation::Delete => "delete",
            };

            let mut record = vec![
                delta.table.clone(),
                delta.id.to_string(),
                op_str.to_string(),
                delta.version.to_string(),
                delta.timestamp.to_string(),
            ];

            // Add data columns
            for col in &all_data_columns {
                record.push(delta.data.get(col).cloned().unwrap_or_default());
            }

            wtr.write_record(&record)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        }

        wtr.flush()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        Ok(())
    }

    pub fn load_deltas(&mut self, parent_dir: &str, files: &[String]) -> std::io::Result<()> {
        use std::path::Path;

        let parent = Path::new(parent_dir);

        for filename in files {
            let csv_path = parent.join(filename);
            let mut rdr = csv::Reader::from_path(&csv_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

            let headers = rdr.headers()
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?
                .clone();

            // Find indices of standard columns
            let table_idx = headers.iter().position(|h| h == "table")
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Missing 'table' column"))?;
            let id_idx = headers.iter().position(|h| h == "id")
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Missing 'id' column"))?;
            let op_idx = headers.iter().position(|h| h == "op")
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Missing 'op' column"))?;
            let version_idx = headers.iter().position(|h| h == "version")
                .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Missing 'version' column"))?;

            for result in rdr.records() {
                let record = result
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

                let table_name = record.get(table_idx).unwrap().to_string();
                let id: i64 = record.get(id_idx).unwrap().parse()
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid id: {}", e)))?;
                let op_str = record.get(op_idx).unwrap();
                let version: u64 = record.get(version_idx).unwrap().parse()
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid version: {}", e)))?;

                // Collect data columns (skip table, id, op, version, timestamp)
                let mut data = HashMap::new();
                for (i, value) in record.iter().enumerate() {
                    if i != table_idx && i != id_idx && i != op_idx && i != version_idx
                       && headers.get(i) != Some(&"timestamp") {
                        if !value.is_empty() {
                            if let Some(col_name) = headers.get(i) {
                                data.insert(col_name.to_string(), value.to_string());
                            }
                        }
                    }
                }

                // Apply the operation
                match op_str {
                    "insert" | "update" => {
                        let row = Row { attr: data };
                        let table_entry = self.tables.entry(table_name.clone())
                            .or_insert_with(Table::new);

                        if op_str == "insert" {
                            table_entry.put(id, row);
                        } else {
                            table_entry.patch(id, row);
                        }
                    }
                    "delete" => {
                        if let Some(table) = self.tables.get_mut(&table_name) {
                            table.del(id);
                        }
                    }
                    _ => {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            format!("Unknown operation: {}", op_str)
                        ));
                    }
                }

                // Update version
                if version > self.version {
                    self.version = version;
                }
            }
        }

        Ok(())
    }
}
