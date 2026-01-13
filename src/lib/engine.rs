use crate::query::Query;
use crate::storage::{Row, Storage, Table};
use crate::wal::{Wal, WalRecord};
use std::path::PathBuf;

pub struct Engine {
    storage: Storage,
    wal: Wal,
    db_name: String,
    data_dir: PathBuf,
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
        let snapshot_path = db_dir.join("db.json");
        let wal_path = db_dir.join("wal.log");

        let mut wal = Wal::new(wal_path.to_str().unwrap())?;

        // Try to load snapshot if it exists
        if snapshot_path.exists() {
            storage.load_snapshot(snapshot_path.to_str().unwrap())?;
        }

        // Collect all records first to avoid borrow issues
        let mut records = Vec::new();
        wal.replay(|rec| {
            records.push(rec);
        })?;

        // Apply all records
        for rec in records {
            match rec {
                WalRecord::Put { table, id, row } => {
                    storage.put(&table, id, row);
                }
                WalRecord::Patch { table, id, row } => {
                    storage.patch(&table, id, row);
                }
                WalRecord::Delete { table, key } => {
                    if let Ok(id) = key.parse::<i64>() {
                        storage.del(&table, id);
                    }
                }
            }
        }

        Ok(Engine {
            storage,
            wal,
            db_name: db_name.to_string(),
            data_dir,
        })
    }

    pub fn insert(&mut self, table: &str, row: Row) -> std::io::Result<()> {
        // Create table if it doesn't exist
        let table_entry = self
            .storage
            .tables
            .entry(table.to_string())
            .or_insert_with(Table::new);

        // Get the next ID (max existing ID + 1, or 1 if empty)
        let next_id = table_entry.rows.keys().max().copied().unwrap_or(0) + 1;

        // Insert the row with auto-incremented ID
        self.storage.put(table, next_id, row.clone());
        self.wal.append(WalRecord::Put {
            table: table.to_string(),
            id: next_id,
            row,
        })?;
        let snapshot_path = self.data_dir.join(&self.db_name).join("db.json");
        self.storage.snapshot(snapshot_path.to_str().unwrap())?;

        Ok(())
    }

    pub fn put(&mut self, table: &str, id: i64, row: Row) -> std::io::Result<()> {
        // Create table if it doesn't exist
        self.storage
            .tables
            .entry(table.to_string())
            .or_insert_with(Table::new);

        self.storage.put(table, id, row.clone());
        self.wal.append(WalRecord::Put {
            table: table.to_string(),
            id,
            row,
        })?;
        let snapshot_path = self.data_dir.join(&self.db_name).join("db.json");
        self.storage.snapshot(snapshot_path.to_str().unwrap())?;
        Ok(())
    }

    pub fn patch(&mut self, table: &str, id: i64, row: Row) -> std::io::Result<()> {
        self.storage.patch(table, id, row.clone());
        self.wal.append(WalRecord::Patch {
            table: table.to_string(),
            id,
            row,
        })?;
        let snapshot_path = self.data_dir.join(&self.db_name).join("db.json");
        self.storage.snapshot(snapshot_path.to_str().unwrap())?;
        Ok(())
    }

    pub fn del(&mut self, table: &str, id: i64) -> std::io::Result<()> {
        self.storage.del(table, id);
        self.wal.append(WalRecord::Delete {
            table: table.to_string(),
            key: id.to_string(),
        })?;
        let snapshot_path = self.data_dir.join(&self.db_name).join("db.json");
        self.storage.snapshot(snapshot_path.to_str().unwrap())?;
        Ok(())
    }

    pub fn query(&self, q: Query) -> Vec<Row> {
        q.execute(&self.storage)
    }

    pub fn snapshot(&mut self) -> std::io::Result<()> {
        let snapshot_path = self.data_dir.join(&self.db_name).join("db.json");
        self.storage.snapshot(snapshot_path.to_str().unwrap())?;
        Ok(())
    }
}
