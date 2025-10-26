use crate::persist::adapters::adapter::PersistAdapter;
use std::collections::HashMap;

pub struct PersistAdaptHashMap {
    store: HashMap<String, String>,
}

impl PersistAdaptHashMap {
    pub fn new() -> Self {
        Self {
            store: HashMap::new(),
        }
    }
}

impl PersistAdapter for PersistAdaptHashMap {
    fn insert(&mut self, name: String, content: String) {
        self.store.insert(name.to_string(), content.to_string());
    }

    fn get(&mut self, name: String) -> Option<String> {
        self.store.get(&name).cloned()
    }

    fn delete(&mut self, name: String) -> bool {
        self.store.remove(&name).is_some()
    }

    fn list_keys(&self) -> Vec<String> {
        self.store.keys().cloned().collect()
    }
}
