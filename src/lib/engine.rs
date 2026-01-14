use crate::query::Query;
use crate::storage::{Row, Storage, Table};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize)]
pub struct SnapshotMetadata {
    pub transaction_id: String,
    pub start_timestamp: u64,
    pub end_timestamp: u64,
    pub prev_snapshot: Option<String>,
    pub files: Vec<String>,
}

pub struct Transaction {
    id: String,
    start_timestamp: u64,
}

pub struct Engine {
    storage: Storage,
    db_name: String,
    data_dir: PathBuf,
    current_transaction: Option<Transaction>,
    latest_snapshot: Option<String>,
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

        // Find the most recent snapshot
        if let Ok(entries) = std::fs::read_dir(&db_dir) {
            let mut snapshots: Vec<String> = entries
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.starts_with("snapshot-") && name.ends_with(".json") {
                        Some(name)
                    } else {
                        None
                    }
                })
                .collect();

            snapshots.sort();
            if let Some(latest) = snapshots.last() {
                let snapshot_path = db_dir.join(latest);

                // Load the snapshot metadata to get the data file
                let metadata_content = std::fs::read_to_string(&snapshot_path)?;
                let metadata: SnapshotMetadata = serde_json::from_str(&metadata_content)
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

                // Load the actual data from the first file in the snapshot
                if let Some(data_file) = metadata.files.first() {
                    let data_path = db_dir.join(data_file);
                    if data_path.exists() {
                        storage.load_snapshot(data_path.to_str().unwrap())?;
                    }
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
        });

        Ok(transaction_id)
    }

    pub fn commit(&mut self) -> std::io::Result<()> {
        let transaction = self.current_transaction.take()
            .ok_or_else(|| std::io::Error::new(
                std::io::ErrorKind::Other,
                "No transaction in progress",
            ))?;

        let end_timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let db_dir = self.data_dir.join(&self.db_name);
        let data_filename = format!("data-{}.json", transaction.id);
        let data_path = db_dir.join(&data_filename);

        // Write the actual data
        self.storage.snapshot(data_path.to_str().unwrap())?;

        // Create snapshot metadata
        let metadata = SnapshotMetadata {
            transaction_id: transaction.id.clone(),
            start_timestamp: transaction.start_timestamp,
            end_timestamp,
            prev_snapshot: self.latest_snapshot.clone(),
            files: vec![data_filename],
        };

        // Write snapshot metadata
        let snapshot_filename = format!("snapshot-{}.json", transaction.id);
        let snapshot_path = db_dir.join(snapshot_filename);
        let metadata_json = serde_json::to_string_pretty(&metadata)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(&snapshot_path, metadata_json)?;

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
        Ok(())
    }

    pub fn query(&self, q: Query) -> Vec<Row> {
        q.execute(&self.storage)
    }

}
