use serde::{Deserialize, Serialize};
use std::collections::{HashMap, BTreeSet};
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
    #[serde(default)]
    pub use_dictionary_encoding: bool,
}

impl Storage {
    pub fn new() -> Self {
        Storage {
            tables: HashMap::new(),
            deltas: Vec::new(),
            version: 0,
            use_dictionary_encoding: true,
        }
    }

    pub fn new_with_config(use_dictionary_encoding: bool) -> Self {
        Storage {
            tables: HashMap::new(),
            deltas: Vec::new(),
            version: 0,
            use_dictionary_encoding,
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

        // Update storage first
        self.tables.entry(table.to_string())
            .or_insert_with(Table::new)
            .put(id, row);

        // Record delta with complete row data after insert
        let complete_data = if let Some(table_data) = self.tables.get(table) {
            if let Some(current_row) = table_data.rows.get(&id) {
                current_row.attr.clone()
            } else {
                HashMap::new()
            }
        } else {
            HashMap::new()
        };

        let delta = DeltaRecord {
            table: table.to_string(),
            id,
            op: Operation::Insert,
            version: self.version,
            timestamp: Self::get_timestamp(),
            data: complete_data,
        };
        self.deltas.push(delta);
    }

    pub fn patch(&mut self, table: &str, id: i64, row: Row) {
        self.version += 1;

        // Update storage first
        self.tables.entry(table.to_string())
            .or_insert_with(Table::new)
            .patch(id, row);

        // Record delta with complete row data after patch
        let complete_data = if let Some(table_data) = self.tables.get(table) {
            if let Some(current_row) = table_data.rows.get(&id) {
                current_row.attr.clone()
            } else {
                HashMap::new()
            }
        } else {
            HashMap::new()
        };

        let delta = DeltaRecord {
            table: table.to_string(),
            id,
            op: Operation::Update,
            version: self.version,
            timestamp: Self::get_timestamp(),
            data: complete_data,
        };
        self.deltas.push(delta);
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
        if self.deltas.is_empty() {
            return Ok(());
        }

        // Collect all unique data columns across all deltas
        // (each delta now contains complete record in delta.data)
        let mut all_data_columns = BTreeSet::new();
        for delta in &self.deltas {
            for key in delta.data.keys() {
                all_data_columns.insert(key.clone());
            }
        }

        if self.use_dictionary_encoding {
            // Dictionary encoding mode - compress values to IDs
            self.write_deltas_with_dictionary(delta_filename, parent_dir, &all_data_columns)
        } else {
            // Plain text mode - write values directly for easier debugging
            self.write_deltas_plain(delta_filename, parent_dir, &all_data_columns)
        }
    }

    fn write_deltas_with_dictionary(&self, delta_filename: &str, parent_dir: &str, all_data_columns: &BTreeSet<String>) -> std::io::Result<()> {
        use std::collections::BTreeMap;
        use std::path::Path;

        let parent = Path::new(parent_dir);
        let csv_path = parent.join(delta_filename);

        // Build dictionaries for each column (value -> id mapping)
        let mut column_dictionaries: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();

        for col_name in all_data_columns {
            let mut value_to_id: BTreeMap<String, usize> = BTreeMap::new();
            let mut next_id = 0;

            // Collect all unique values for this column from delta.data
            // (delta.data now contains complete records)
            for delta in &self.deltas {
                if let Some(value) = delta.data.get(col_name) {
                    if !value_to_id.contains_key(value) {
                        value_to_id.insert(value.clone(), next_id);
                        next_id += 1;
                    }
                }
            }

            column_dictionaries.insert(col_name.clone(), value_to_id);
        }

        // Write dictionary files for each column
        let base_filename = delta_filename.trim_end_matches(".csv");
        for (col_name, value_to_id) in &column_dictionaries {
            let dict_filename = format!("{}.{}.dict.csv", base_filename, col_name);
            let dict_path = parent.join(&dict_filename);

            let mut dict_wtr = csv::Writer::from_path(&dict_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

            // Write header: id, value
            dict_wtr.write_record(&["id", "value"])
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

            // Write all value mappings sorted by id
            let mut id_to_value: Vec<(usize, String)> = value_to_id
                .iter()
                .map(|(v, id)| (*id, v.clone()))
                .collect();
            id_to_value.sort_by_key(|(id, _)| *id);

            for (id, value) in id_to_value {
                dict_wtr.write_record(&[id.to_string(), value])
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            }

            dict_wtr.flush()
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        }

        // Write main delta file with IDs instead of values
        let mut wtr = csv::Writer::from_path(&csv_path)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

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

        // Write each delta with dictionary IDs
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

            // Add data columns as dictionary IDs from delta.data (complete record)
            for col in all_data_columns {
                if let Some(value) = delta.data.get(col) {
                    let dict_id = column_dictionaries.get(col).unwrap().get(value).unwrap();
                    record.push(dict_id.to_string());
                } else {
                    record.push(String::new()); // Empty for missing values
                }
            }

            wtr.write_record(&record)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        }

        wtr.flush()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        Ok(())
    }

    fn write_deltas_plain(&self, delta_filename: &str, parent_dir: &str, all_data_columns: &BTreeSet<String>) -> std::io::Result<()> {
        use std::path::Path;

        let parent = Path::new(parent_dir);
        let csv_path = parent.join(delta_filename);

        // Write delta file with plain text values
        let mut wtr = csv::Writer::from_path(&csv_path)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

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

        // Write each delta with plain text values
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

            // Add data columns as plain text values from delta.data (complete record)
            for col in all_data_columns {
                if let Some(value) = delta.data.get(col) {
                    record.push(value.clone());
                } else {
                    record.push(String::new()); // Empty for missing values
                }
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
        use std::collections::BTreeMap;

        let parent = Path::new(parent_dir);

        for filename in files {
            let csv_path = parent.join(filename);

            // Load dictionary files for this delta file
            let base_filename = filename.trim_end_matches(".csv");
            let mut column_dictionaries: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();

            // Find all dictionary files for this delta
            if let Ok(entries) = std::fs::read_dir(parent) {
                for entry in entries.flatten() {
                    let dict_filename = entry.file_name().to_string_lossy().to_string();
                    if dict_filename.starts_with(base_filename) && dict_filename.ends_with(".dict.csv") {
                        // Extract column name from filename: delta-xxx-0.column_name.dict.csv
                        let parts: Vec<&str> = dict_filename.split('.').collect();
                        if parts.len() >= 3 {
                            let col_name = parts[parts.len() - 3].to_string();

                            // Load dictionary
                            let dict_path = entry.path();
                            let mut dict_rdr = csv::Reader::from_path(&dict_path)
                                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

                            let mut id_to_value = BTreeMap::new();
                            for result in dict_rdr.records() {
                                let record = result.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
                                if record.len() >= 2 {
                                    let dict_id: usize = record.get(0).unwrap().parse()
                                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid dict id: {}", e)))?;
                                    let value = record.get(1).unwrap().to_string();
                                    id_to_value.insert(dict_id, value);
                                }
                            }

                            column_dictionaries.insert(col_name, id_to_value);
                        }
                    }
                }
            }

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

                // Collect data columns and resolve dictionary IDs
                let mut data = HashMap::new();
                for (i, value_or_id) in record.iter().enumerate() {
                    if i != table_idx && i != id_idx && i != op_idx && i != version_idx
                       && headers.get(i) != Some(&"timestamp") {
                        if !value_or_id.is_empty() {
                            if let Some(col_name) = headers.get(i) {
                                // Try to resolve as dictionary ID, fallback to direct value
                                let actual_value = if let Some(dict) = column_dictionaries.get(col_name) {
                                    if let Ok(dict_id) = value_or_id.parse::<usize>() {
                                        dict.get(&dict_id).cloned().unwrap_or_else(|| value_or_id.to_string())
                                    } else {
                                        value_or_id.to_string()
                                    }
                                } else {
                                    value_or_id.to_string()
                                };

                                data.insert(col_name.to_string(), actual_value);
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
