use crate::query::Query;
use crate::storage::{Row, Storage, Table};
use crate::wal::{Wal, WalRecord};

pub struct Engine {
    storage: Storage,
    wal: Wal,
}

impl Engine {
    pub fn open() -> std::io::Result<Self> {
        let mut storage = Storage::new();
        let mut wal = Wal::new("wal.log")?;

        // Try to load snapshot if it exists
        if std::path::Path::new("db.json").exists() {
            storage.load_snapshot()?;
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
                WalRecord::Insert { .. } => {
                    // Insert without specific ID (would need auto-increment logic)
                }
            }
        }

        Ok(Engine { storage, wal })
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
        self.storage.snapshot()?;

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
        self.storage.snapshot()?;
        Ok(())
    }

    pub fn patch(&mut self, table: &str, id: i64, row: Row) -> std::io::Result<()> {
        self.storage.patch(table, id, row.clone());
        self.wal.append(WalRecord::Patch {
            table: table.to_string(),
            id,
            row,
        })?;
        self.storage.snapshot()?;
        Ok(())
    }

    pub fn del(&mut self, table: &str, id: i64) -> std::io::Result<()> {
        self.storage.del(table, id);
        self.wal.append(WalRecord::Delete {
            table: table.to_string(),
            key: id.to_string(),
        })?;
        self.storage.snapshot()?;
        Ok(())
    }

    pub fn query(&self, q: Query) -> Vec<Row> {
        q.execute(&self.storage)
    }

    pub fn snapshot(&mut self) -> std::io::Result<()> {
        self.storage.snapshot()?;
        Ok(())
    }
}
