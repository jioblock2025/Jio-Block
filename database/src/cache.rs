use parking_lot::RwLock;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

#[derive(Debug)]
pub struct Cache<K, V> {
    map: RwLock<HashMap<K, Arc<V>>>,
    max_size: usize,
}

impl<K, V> Cache<K, V>
where
    K: Eq + Hash + Clone,
    V: Clone,
{
    pub fn new(max_size: usize) -> Self {
        Self {
            map: RwLock::new(HashMap::new()),
            max_size,
        }
    }

    pub fn get(&self, key: &K) -> Option<Arc<V>> {
        self.map.read().get(key).cloned()
    }

    pub fn insert(&self, key: K, value: V) -> Option<Arc<V>> {
        let mut map = self.map.write();

        // If at max capacity, remove oldest entry (simple FIFO eviction)
        if map.len() >= self.max_size {
            let oldest_key = map.keys().next().cloned();
            if let Some(oldest) = oldest_key {
                map.remove(&oldest);
            }
        }

        map.insert(key, Arc::new(value))
    }

    pub fn remove(&self, key: &K) -> Option<Arc<V>> {
        self.map.write().remove(key)
    }

    pub fn clear(&self) {
        self.map.write().clear();
    }

    pub fn len(&self) -> usize {
        self.map.read().len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.read().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_operations() {
        let cache = Cache::new(3);

        // Test insert and get
        cache.insert("key1", "value1");
        assert_eq!(*cache.get(&"key1").unwrap(), "value1");

        // Test max size
        cache.insert("key2", "value2");
        cache.insert("key3", "value3");
        cache.insert("key4", "value4"); // Should evict key1

        assert_eq!(cache.len(), 3);
        assert!(cache.get(&"key1").is_none());
        assert!(cache.get(&"key4").is_some());
    }
}
