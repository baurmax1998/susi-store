use crate::query::Query;
use crate::storage::{Row, Storage, Table};
use crate::schema::Schema;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ColumnStatistics {
    pub min: Option<String>,
    pub max: Option<String>,
    pub has_nulls: bool,
    pub unique_count: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileStatistics {
    pub filename: String,
    pub columns: HashMap<String, ColumnStatistics>,
}

#[derive(Serialize, Deserialize)]
pub struct SnapshotMetadata {
    pub transaction_id: String,
    pub start_timestamp: u64,
    pub end_timestamp: u64,
    pub prev_snapshot: Option<String>,
    pub files: Vec<String>,
    #[serde(default)]
    pub file_statistics: Vec<FileStatistics>,
    pub schema_version: u64,
}

#[derive(Serialize, Deserialize)]
pub struct Latest {
    pub current_snapshot: String,
    pub schema_version: u64,
}

pub struct Transaction {
    id: String,
    start_timestamp: u64,
    delta_files: Vec<String>,
    file_statistics: Vec<FileStatistics>,
    delta_counter: usize,
}

pub struct Engine {
    storage: Storage,
    db_name: String,
    data_dir: PathBuf,
    current_transaction: Option<Transaction>,
    latest_snapshot: Option<String>,
    schema: Schema,
}

impl Engine {
    pub fn open(db_name: &str) -> std::io::Result<Self> {
        Self::open_with_dir(db_name, "data")
    }

    pub fn open_with_dir(db_name: &str, data_dir: &str) -> std::io::Result<Self> {
        let data_dir = PathBuf::from(data_dir);
        let db_dir = data_dir.join(db_name);

        // Create database directory if it doesn't exist
        std::fs::create_dir_all(&db_dir)?;

        let mut storage = Storage::new();
        let mut latest_snapshot = None;
        let mut schema = Schema::new();

        // Load schema and data from latest.json if it exists
        let latest_path = db_dir.join("latest.json");
        if latest_path.exists() {
            let latest_content = std::fs::read_to_string(&latest_path)?;
            let latest: Latest = serde_json::from_str(&latest_content)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

            // Load the schema for the version specified in latest.json
            let schema_filename = format!("schema-v{}.json", latest.schema_version);
            let schema_path = db_dir.join(&schema_filename);
            if schema_path.exists() {
                let schema_content = std::fs::read_to_string(&schema_path)?;
                schema = serde_json::from_str(&schema_content)
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            }

            // Load the snapshot metadata
            let snapshot_filename = format!("snapshot-{}.json", latest.current_snapshot);
            let snapshot_path = db_dir.join(&snapshot_filename);
            if snapshot_path.exists() {
                let metadata_content = std::fs::read_to_string(&snapshot_path)?;
                let metadata: SnapshotMetadata = serde_json::from_str(&metadata_content)
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

                // Load delta files from all snapshots up to this one
                let mut all_delta_files = Vec::new();
                let mut current_snapshot_id = Some(latest.current_snapshot.clone());

                // Collect delta files by following the snapshot chain
                while let Some(snap_id) = current_snapshot_id {
                    let snap_path = db_dir.join(format!("snapshot-{}.json", snap_id));
                    if snap_path.exists() {
                        let snap_content = std::fs::read_to_string(&snap_path)?;
                        let snap_meta: SnapshotMetadata = serde_json::from_str(&snap_content)
                            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

                        // Add files from this snapshot (in reverse order for correct replay)
                        all_delta_files.extend(snap_meta.files.iter().cloned());

                        current_snapshot_id = snap_meta.prev_snapshot;
                    } else {
                        break;
                    }
                }

                // Reverse to get chronological order
                all_delta_files.reverse();

                // Replay all deltas
                if !all_delta_files.is_empty() {
                    storage.load_deltas(db_dir.to_str().unwrap(), &all_delta_files)?;
                }

                latest_snapshot = Some(metadata.transaction_id);
            }
        }

        Ok(Engine {
            storage,
            db_name: db_name.to_string(),
            data_dir,
            current_transaction: None,
            latest_snapshot,
            schema,
        })
    }

    fn generate_transaction_id() -> String {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();

        let mut rng = rand::rng();
        let random_string: String = (0..8)
            .map(|_| {
                let idx = rng.random_range(0..36);
                if idx < 10 {
                    (b'0' + idx) as char
                } else {
                    (b'a' + (idx - 10)) as char
                }
            })
            .collect();

        format!("{}-{}", timestamp, random_string)
    }

    pub fn begin_transaction(&mut self) -> std::io::Result<String> {
        if self.current_transaction.is_some() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Transaction already in progress",
            ));
        }

        let transaction_id = Self::generate_transaction_id();
        let start_timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        self.current_transaction = Some(Transaction {
            id: transaction_id.clone(),
            start_timestamp,
            delta_files: Vec::new(),
            file_statistics: Vec::new(),
            delta_counter: 0,
        });

        Ok(transaction_id)
    }

    pub fn set_schema(&mut self, schema: Schema) -> std::io::Result<()> {
        if self.current_transaction.is_none() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "No transaction in progress. Call begin_transaction() first.",
            ));
        }

        // If there's no existing schema (version 1 and no tables), this is the first schema
        if self.schema.version == 1 && self.schema.tables.is_empty() {
            self.schema = schema;
        } else if self.schema.has_changes(&schema) {
            // Schema has changed, increment version
            let mut new_schema = schema;
            new_schema.version = self.schema.version + 1;
            self.schema = new_schema;
        } else {
            // Schema hasn't changed, keep current version
            let mut new_schema = schema;
            new_schema.version = self.schema.version;
            self.schema = new_schema;
        }

        Ok(())
    }

    fn save_schema(&self) -> std::io::Result<()> {
        let db_dir = self.data_dir.join(&self.db_name);

        // Save only versioned schema file
        let schema_filename = format!("schema-v{}.json", self.schema.version);
        let schema_path = db_dir.join(&schema_filename);
        let schema_json = serde_json::to_string_pretty(&self.schema)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(&schema_path, schema_json)?;

        Ok(())
    }

    fn save_latest(&self, transaction_id: &str) -> std::io::Result<()> {
        let db_dir = self.data_dir.join(&self.db_name);
        let latest_path = db_dir.join("latest.json");

        let latest = Latest {
            current_snapshot: transaction_id.to_string(),
            schema_version: self.schema.version,
        };

        let latest_json = serde_json::to_string_pretty(&latest)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(&latest_path, latest_json)?;

        Ok(())
    }

    fn calculate_statistics(&self, csv_path: &std::path::Path) -> std::io::Result<FileStatistics> {
        use std::collections::HashSet;

        let mut rdr = csv::Reader::from_path(csv_path)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        let headers = rdr.headers()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?
            .clone();

        let mut column_stats: HashMap<String, (Option<String>, Option<String>, bool, HashSet<String>)> = HashMap::new();

        // Initialize column stats
        for header in headers.iter() {
            column_stats.insert(header.to_string(), (None, None, false, HashSet::new()));
        }

        // Process each record
        for result in rdr.records() {
            let record = result.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

            for (i, value) in record.iter().enumerate() {
                if let Some(col_name) = headers.get(i) {
                    let stats = column_stats.get_mut(col_name).unwrap();

                    if value.is_empty() {
                        stats.2 = true; // has_nulls
                    } else {
                        // Update min
                        if stats.0.is_none() || value < stats.0.as_ref().unwrap() {
                            stats.0 = Some(value.to_string());
                        }

                        // Update max
                        if stats.1.is_none() || value > stats.1.as_ref().unwrap() {
                            stats.1 = Some(value.to_string());
                        }

                        // Track unique values
                        stats.3.insert(value.to_string());
                    }
                }
            }
        }

        // Convert to final format
        let columns = column_stats
            .into_iter()
            .map(|(col_name, (min, max, has_nulls, unique_values))| {
                (
                    col_name,
                    ColumnStatistics {
                        min,
                        max,
                        has_nulls,
                        unique_count: unique_values.len(),
                    },
                )
            })
            .collect();

        Ok(FileStatistics {
            filename: csv_path.file_name().unwrap().to_string_lossy().to_string(),
            columns,
        })
    }

    fn flush_deltas(&mut self) -> std::io::Result<()> {
        // Only flush if there are deltas to write
        if self.storage.deltas.is_empty() {
            return Ok(());
        }

        let db_dir = self.data_dir.join(&self.db_name);

        // Get transaction ID and file count
        let (transaction_id, file_count) = {
            let transaction = self.current_transaction.as_ref()
                .ok_or_else(|| std::io::Error::new(
                    std::io::ErrorKind::Other,
                    "No transaction in progress",
                ))?;
            (transaction.id.clone(), transaction.delta_files.len())
        };

        // Create filename with transaction ID and counter
        let delta_filename = format!("delta-{}-{}.csv", transaction_id, file_count);

        // Write deltas to file
        self.storage.write_deltas(&delta_filename, db_dir.to_str().unwrap())?;

        // Calculate statistics for the written file
        let csv_path = db_dir.join(&delta_filename);
        let stats = self.calculate_statistics(&csv_path)?;

        // Track the filename and statistics
        let transaction = self.current_transaction.as_mut().unwrap();
        transaction.delta_files.push(delta_filename);
        transaction.file_statistics.push(stats);

        // Clear deltas after writing
        self.storage.clear_deltas();

        // Reset counter
        transaction.delta_counter = 0;

        Ok(())
    }

    pub fn commit(&mut self) -> std::io::Result<()> {
        let mut transaction = self.current_transaction.take()
            .ok_or_else(|| std::io::Error::new(
                std::io::ErrorKind::Other,
                "No transaction in progress",
            ))?;

        let end_timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let db_dir = self.data_dir.join(&self.db_name);

        // Save schema first
        self.save_schema()?;

        // Write remaining deltas (if any)
        if !self.storage.deltas.is_empty() {
            let delta_filename = format!("delta-{}-{}.csv", transaction.id, transaction.delta_files.len());
            self.storage.write_deltas(&delta_filename, db_dir.to_str().unwrap())?;

            // Calculate statistics for the last file
            let csv_path = db_dir.join(&delta_filename);
            let stats = self.calculate_statistics(&csv_path)?;

            transaction.delta_files.push(delta_filename);
            transaction.file_statistics.push(stats);
            self.storage.clear_deltas();
        }

        // Create snapshot metadata with all delta files and statistics
        let metadata = SnapshotMetadata {
            transaction_id: transaction.id.clone(),
            start_timestamp: transaction.start_timestamp,
            end_timestamp,
            prev_snapshot: self.latest_snapshot.clone(),
            files: transaction.delta_files,
            file_statistics: transaction.file_statistics,
            schema_version: self.schema.version,
        };

        // Write snapshot metadata
        let snapshot_filename = format!("snapshot-{}.json", transaction.id);
        let snapshot_path = db_dir.join(snapshot_filename);
        let metadata_json = serde_json::to_string_pretty(&metadata)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(&snapshot_path, metadata_json)?;

        // Save latest.json
        self.save_latest(&transaction.id)?;

        self.latest_snapshot = Some(transaction.id);

        Ok(())
    }

    pub fn insert(&mut self, table: &str, row: Row) -> std::io::Result<()> {
        if self.current_transaction.is_none() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "No transaction in progress. Call begin_transaction() first.",
            ));
        }

        let table_entry = self
            .storage
            .tables
            .entry(table.to_string())
            .or_insert_with(Table::new);

        let next_id = table_entry.rows.keys().max().copied().unwrap_or(0) + 1;
        self.storage.put(table, next_id, row);

        // Check if we need to flush deltas
        if let Some(transaction) = &mut self.current_transaction {
            transaction.delta_counter += 1;
            if transaction.delta_counter >= 1000 {
                self.flush_deltas()?;
            }
        }

        Ok(())
    }

    pub fn put(&mut self, table: &str, id: i64, row: Row) -> std::io::Result<()> {
        if self.current_transaction.is_none() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "No transaction in progress. Call begin_transaction() first.",
            ));
        }

        self.storage
            .tables
            .entry(table.to_string())
            .or_insert_with(Table::new);

        self.storage.put(table, id, row);

        // Check if we need to flush deltas
        if let Some(transaction) = &mut self.current_transaction {
            transaction.delta_counter += 1;
            if transaction.delta_counter >= 1000 {
                self.flush_deltas()?;
            }
        }

        Ok(())
    }

    pub fn patch(&mut self, table: &str, id: i64, row: Row) -> std::io::Result<()> {
        if self.current_transaction.is_none() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "No transaction in progress. Call begin_transaction() first.",
            ));
        }

        self.storage.patch(table, id, row);

        // Check if we need to flush deltas
        if let Some(transaction) = &mut self.current_transaction {
            transaction.delta_counter += 1;
            if transaction.delta_counter >= 1000 {
                self.flush_deltas()?;
            }
        }

        Ok(())
    }

    pub fn del(&mut self, table: &str, id: i64) -> std::io::Result<()> {
        if self.current_transaction.is_none() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "No transaction in progress. Call begin_transaction() first.",
            ));
        }

        self.storage.del(table, id);

        // Check if we need to flush deltas
        if let Some(transaction) = &mut self.current_transaction {
            transaction.delta_counter += 1;
            if transaction.delta_counter >= 1000 {
                self.flush_deltas()?;
            }
        }

        Ok(())
    }

    pub fn query(&self, q: Query) -> Vec<Row> {
        q.execute(&self.storage)
    }

    pub fn get_tables(&self) -> Vec<String> {
        let mut tables: Vec<String> = self.storage.tables.keys().cloned().collect();
        tables.sort();
        tables
    }

    pub fn get_table_columns(&self, table_name: &str) -> Vec<String> {
        // Get column order from schema
        if let Some(table_schema) = self.schema.tables.get(table_name) {
            if !table_schema.field_order.is_empty() {
                // Use field_order if available
                table_schema.field_order.clone()
            } else {
                // Fallback to alphabetical order from fields
                let mut columns: Vec<String> = table_schema.fields.keys().cloned().collect();
                columns.sort();
                columns
            }
        } else {
            // Fallback: collect from data (alphabetically)
            let mut columns = std::collections::BTreeSet::new();
            if let Some(table) = self.storage.tables.get(table_name) {
                for row in table.rows.values() {
                    for key in row.attr.keys() {
                        columns.insert(key.clone());
                    }
                }
            }
            columns.into_iter().collect()
        }
    }

}
