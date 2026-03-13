//! Write-Ahead Log abstraction (in-memory stub).
//!
//! This implementation is intentionally simple and does not
//! persist to disk. It is sufficient to make the workspace
//! compile and to support basic testing. A production version
//! can later replace this with a RocksDB- or file-backed WAL.

use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("other storage error: {0}")]
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    // Placeholder for log entry fields.
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub up_to_index: u64,
}

impl Snapshot {
    pub fn new(up_to_index: u64) -> Self {
        Self { up_to_index }
    }

    pub fn apply_entry(&mut self, _entry: &LogEntry) {
        // Apply log entries to snapshot state (stub).
    }

    pub fn serialize(&self) -> Result<Vec<u8>, StorageError> {
        Ok(Vec::new())
    }
}

pub struct WriteAheadLog {
    entries: Vec<LogEntry>,
}

impl WriteAheadLog {
    pub fn open(_path: &std::path::Path) -> Result<Self, StorageError> {
        Ok(Self { entries: Vec::new() })
    }

    pub fn append(&mut self, entry: &LogEntry) -> Result<u64, StorageError> {
        self.entries.push(entry.clone());
        Ok(self.entries.len() as u64)
    }

    pub fn get_entries(&self, start: u64, end: u64) -> Result<Vec<LogEntry>, StorageError> {
        let start_idx = (start.saturating_sub(1)) as usize;
        let end_idx = (end as usize).min(self.entries.len());
        Ok(self.entries[start_idx..end_idx].to_vec())
    }

    pub fn create_snapshot(&self, up_to_index: u64) -> Result<Snapshot, StorageError> {
        let mut snapshot = Snapshot::new(up_to_index);

        for entry in self
            .entries
            .iter()
            .take(up_to_index as usize)
        {
            snapshot.apply_entry(entry);
        }

        // In a real implementation we would persist this snapshot.
        let _ = snapshot.serialize()?;

        Ok(snapshot)
    }
}

