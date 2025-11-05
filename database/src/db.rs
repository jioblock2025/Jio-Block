use rocksdb::{DB, Options, WriteBatch};
use std::path::Path;
use parking_lot::RwLock;
use std::sync::Arc;

#[derive(Debug)]
pub struct Database {
    db: Arc<RwLock<DB>>,
}

impl Database {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, rocksdb::Error> {
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.set_max_open_files(10000);
        opts.set_write_buffer_size(64 * 1024 * 1024); // 64MB
        opts.set_max_write_buffer_number(3);
        opts.set_target_file_size_base(64 * 1024 * 1024); // 64MB

        let db = DB::open(&opts, path)?;
        Ok(Self {
            db: Arc::new(RwLock::new(db)),
        })
    }

    pub fn put<K: AsRef<[u8]>, V: AsRef<[u8]>>(&self, key: K, value: V) -> Result<(), rocksdb::Error> {
        self.db.write().put(key, value)
    }

    pub fn get<K: AsRef<[u8]>>(&self, key: K) -> Result<Option<Vec<u8>>, rocksdb::Error> {
        self.db.read().get(key)
    }

    pub fn delete<K: AsRef<[u8]>>(&self, key: K) -> Result<(), rocksdb::Error> {
        self.db.write().delete(key)
    }

    pub fn write(&self, batch: WriteBatch) -> Result<(), rocksdb::Error> {
        self.db.write().write(batch)
    }

    pub fn iterator(&self) -> impl Iterator<Item = Result<(Box<[u8]>, Box<[u8]>), rocksdb::Error>> {
        self.db.read().iterator(rocksdb::IteratorMode::Start).collect::<Vec<_>>().into_iter()
    }

    pub fn prefix_iterator<P: AsRef<[u8]>>(&self, prefix: P) -> impl Iterator<Item = Result<(Box<[u8]>, Box<[u8]>), rocksdb::Error>> {
        self.db.read().prefix_iterator(prefix).collect::<Vec<_>>().into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_database_operations() {
        let temp_dir = TempDir::new().unwrap();
        let db = Database::open(temp_dir.path()).unwrap();

        // Test put and get
        db.put(b"key1", b"value1").unwrap();
        let value = db.get(b"key1").unwrap();
        assert_eq!(value, Some(b"value1".to_vec()));

        // Test delete
        db.delete(b"key1").unwrap();
        let value = db.get(b"key1").unwrap();
        assert_eq!(value, None);
    }
}
