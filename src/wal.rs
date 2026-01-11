use std::fs::{File, OpenOptions};
use std::io::{Write, BufReader, BufWriter};
use serde::{Deserialize, Serialize};
use crate::storage::Row;

pub type Lsn = u64;

#[derive(Serialize, Deserialize, Clone)]
pub enum WalRecord {
    Insert { table: String, row: Row },
    Put { table: String, id: i64, row: Row },
    Patch { table: String, id: i64, row: Row },
    Delete { table: String, key: String },
}

pub struct Wal {
    file: File,
    writer: BufWriter<File>,
    next_lsn: Lsn,
    path: String,
}

impl Wal {
    pub fn new(path: &str) -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;

        let writer_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;

        let writer = BufWriter::new(writer_file);

        Ok(Wal {
            file,
            writer,
            next_lsn: 0,
            path: path.to_string(),
        })
    }

    pub fn append(&mut self, rec: WalRecord) -> std::io::Result<Lsn> {
        let json = serde_json::to_string(&rec)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        writeln!(self.writer, "{}", json)?;
        self.writer.flush()?;

        let current_lsn = self.next_lsn;
        self.next_lsn += 1;

        Ok(current_lsn)
    }

    pub fn replay<F>(&mut self, mut apply: F) -> std::io::Result<()>
    where
        F: FnMut(WalRecord),
    {
        let file = OpenOptions::new()
            .read(true)
            .open(&self.path)?;

        let reader = BufReader::new(file);

        for line in std::io::BufRead::lines(reader) {
            let line = line?;
            if !line.trim().is_empty() {
                if let Ok(record) = serde_json::from_str::<WalRecord>(&line) {
                    apply(record);
                }
            }
        }

        Ok(())
    }

    pub fn reset(&mut self) -> std::io::Result<()> {
        self.file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&self.path)?;

        self.writer = BufWriter::new(OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?);

        self.next_lsn = 0;

        Ok(())
    }

    pub fn get_path(&self) -> &str {
        &self.path
    }
}
