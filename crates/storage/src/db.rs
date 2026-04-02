use std::path::Path;
use std::sync::Arc;

use rocksdb::{ColumnFamilyDescriptor, Options, DB};
use thiserror::Error;
use tracing::info;

use crate::columns::ALL_COLUMN_FAMILIES;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("rocksdb error: {0}")]
    RocksDb(#[from] rocksdb::Error),

    #[error("column family not found: {0}")]
    ColumnFamilyNotFound(String),

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("key not found")]
    NotFound,
}

/// Main database wrapper around RocksDB.
pub struct Database {
    db: Arc<DB>,
}

impl Database {
    /// Open the database at the given path, creating column families as needed.
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        let mut db_opts = Options::default();
        db_opts.create_if_missing(true);
        db_opts.create_missing_column_families(true);
        db_opts.set_max_background_jobs(4);
        db_opts.set_write_buffer_size(64 * 1024 * 1024); // 64 MB
        db_opts.set_max_write_buffer_number(3);

        let cf_descriptors: Vec<ColumnFamilyDescriptor> = ALL_COLUMN_FAMILIES
            .iter()
            .map(|name| {
                let mut cf_opts = Options::default();
                cf_opts.set_write_buffer_size(32 * 1024 * 1024);
                ColumnFamilyDescriptor::new(*name, cf_opts)
            })
            .collect();

        let db = DB::open_cf_descriptors(&db_opts, path, cf_descriptors)?;
        info!("database opened at {}", path.display());

        Ok(Self { db: Arc::new(db) })
    }

    /// Open a temporary in-memory database for testing.
    pub fn open_temp() -> Result<Self, StorageError> {
        let tmp_dir = tempfile::tempdir().map_err(|e| StorageError::Serialization(e.to_string()))?;
        Self::open(tmp_dir.path())
    }

    /// Get a value from a column family.
    pub fn get(&self, cf_name: &str, key: &[u8]) -> Result<Option<Vec<u8>>, StorageError> {
        let cf = self
            .db
            .cf_handle(cf_name)
            .ok_or_else(|| StorageError::ColumnFamilyNotFound(cf_name.to_string()))?;
        Ok(self.db.get_cf(&cf, key)?)
    }

    /// Put a value into a column family.
    pub fn put(&self, cf_name: &str, key: &[u8], value: &[u8]) -> Result<(), StorageError> {
        let cf = self
            .db
            .cf_handle(cf_name)
            .ok_or_else(|| StorageError::ColumnFamilyNotFound(cf_name.to_string()))?;
        self.db.put_cf(&cf, key, value)?;
        Ok(())
    }

    /// Delete a key from a column family.
    pub fn delete(&self, cf_name: &str, key: &[u8]) -> Result<(), StorageError> {
        let cf = self
            .db
            .cf_handle(cf_name)
            .ok_or_else(|| StorageError::ColumnFamilyNotFound(cf_name.to_string()))?;
        self.db.delete_cf(&cf, key)?;
        Ok(())
    }

    /// Check if a key exists in a column family.
    pub fn exists(&self, cf_name: &str, key: &[u8]) -> Result<bool, StorageError> {
        Ok(self.get(cf_name, key)?.is_some())
    }

    /// Write a batch of operations atomically.
    pub fn write_batch(&self, ops: Vec<BatchOp>) -> Result<(), StorageError> {
        let mut batch = rocksdb::WriteBatch::default();
        for op in ops {
            let cf = self
                .db
                .cf_handle(&op.cf_name)
                .ok_or_else(|| StorageError::ColumnFamilyNotFound(op.cf_name.clone()))?;
            match op.kind {
                BatchOpKind::Put(value) => batch.put_cf(&cf, &op.key, &value),
                BatchOpKind::Delete => batch.delete_cf(&cf, &op.key),
            }
        }
        self.db.write(batch)?;
        Ok(())
    }

    /// Get the underlying Arc<DB> for advanced usage.
    pub fn inner(&self) -> &Arc<DB> {
        &self.db
    }
}

/// A single operation in a write batch.
pub struct BatchOp {
    pub cf_name: String,
    pub key: Vec<u8>,
    pub kind: BatchOpKind,
}

pub enum BatchOpKind {
    Put(Vec<u8>),
    Delete,
}

impl BatchOp {
    pub fn put(cf_name: &str, key: Vec<u8>, value: Vec<u8>) -> Self {
        Self {
            cf_name: cf_name.to_string(),
            key,
            kind: BatchOpKind::Put(value),
        }
    }

    pub fn delete(cf_name: &str, key: Vec<u8>) -> Self {
        Self {
            cf_name: cf_name.to_string(),
            key,
            kind: BatchOpKind::Delete,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_and_basic_ops() {
        let tmp = tempfile::tempdir().unwrap();
        let db = Database::open(tmp.path()).unwrap();

        // Put and get
        db.put("accounts", b"test_key", b"test_value").unwrap();
        let val = db.get("accounts", b"test_key").unwrap();
        assert_eq!(val, Some(b"test_value".to_vec()));

        // Exists
        assert!(db.exists("accounts", b"test_key").unwrap());
        assert!(!db.exists("accounts", b"nonexistent").unwrap());

        // Delete
        db.delete("accounts", b"test_key").unwrap();
        assert!(!db.exists("accounts", b"test_key").unwrap());
    }

    #[test]
    fn test_write_batch() {
        let tmp = tempfile::tempdir().unwrap();
        let db = Database::open(tmp.path()).unwrap();

        let ops = vec![
            BatchOp::put("accounts", b"key1".to_vec(), b"val1".to_vec()),
            BatchOp::put("accounts", b"key2".to_vec(), b"val2".to_vec()),
        ];
        db.write_batch(ops).unwrap();

        assert_eq!(db.get("accounts", b"key1").unwrap(), Some(b"val1".to_vec()));
        assert_eq!(db.get("accounts", b"key2").unwrap(), Some(b"val2".to_vec()));
    }
}
