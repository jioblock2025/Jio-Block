use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug)]
pub struct Registry<K, V> {
    items: RwLock<HashMap<K, Arc<V>>>,
}

impl<K, V> Registry<K, V>
where
    K: Eq + std::hash::Hash + Clone,
{
    pub fn new() -> Self {
        Self {
            items: RwLock::new(HashMap::new()),
        }
    }

    pub fn register(&self, key: K, item: V) {
        self.items.write().insert(key, Arc::new(item));
    }

    pub fn get(&self, key: &K) -> Option<Arc<V>> {
        self.items.read().get(key).cloned()
    }

    pub fn remove(&self, key: &K) -> Option<Arc<V>> {
        self.items.write().remove(key)
    }

    pub fn contains(&self, key: &K) -> bool {
        self.items.read().contains_key(key)
    }

    pub fn keys(&self) -> Vec<K> {
        self.items.read().keys().cloned().collect()
    }

    pub fn clear(&self) {
        self.items.write().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_operations() {
        let registry: Registry<&str, String> = Registry::new();

        registry.register("key1", "value1".to_string());
        assert!(registry.contains(&"key1"));
        assert_eq!(*registry.get(&"key1").unwrap(), "value1");

        registry.remove(&"key1");
        assert!(!registry.contains(&"key1"));
    }
}
