use crate::persist::adapters::adapter::PersistAdapter;
use std::{collections::HashMap, fs::{self, File}, io::Write};

pub struct PersistAdaptJSON {
    store: HashMap<String, String>,
}

impl PersistAdaptJSON {
    pub fn new() -> Self {
        let store = fs::read_to_string("store/notes.json")
            .ok()
            .and_then(|content| serde_json::from_str(&content).ok())
            .unwrap_or_else(HashMap::new);

        Self { store }
    }
}


fn persist_to_json(store: &HashMap<String, String>) -> Option<()> {
    let json_content = serde_json::to_string(store).unwrap();
    
    let mut file = File::create("store/notes.json").ok()?;
    file.write_all(json_content.as_bytes()).ok()?;

    Some(())
}

impl PersistAdapter for PersistAdaptJSON {
    fn insert(&mut self, name: String, content: String) {
        self.store.insert(name.to_string(), content.to_string());
        persist_to_json(&self.store);
    }

    fn get(&mut self, name: String) -> Option<String> {
        self.store.get(&name).cloned()
    }

    fn delete(&mut self, name: String) -> bool {
        let remove_res = self.store.remove(&name).is_some();
        persist_to_json(&self.store);

        remove_res
    }

    fn list_keys(&self) -> Vec<String> {
        self.store.keys().cloned().collect()
    }
}
