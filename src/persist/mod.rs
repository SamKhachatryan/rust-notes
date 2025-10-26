pub mod adapters;

use adapters::adapter::PersistAdapter;

pub type PersistAdapterBox = Box<dyn PersistAdapter + Send + Sync + 'static>;

pub struct Persist {
    adapter: PersistAdapterBox,
}

impl Persist {
    pub fn get_adapter(name: String) -> PersistAdapterBox {
        match name.as_str() {
            "json" => Box::new(adapters::json::PersistAdaptJSON::new()),
            "hashmap" => Box::new(adapters::hashmap::PersistAdaptHashMap::new()),
            "sqlite" => Box::new(adapters::sqlite::PersistAdaptSQLLite::new()),
            _ => Box::new(adapters::hashmap::PersistAdaptHashMap::new()),
        }
    }

    pub fn adapt(adapter: PersistAdapterBox) -> Self
    {
        Persist {
            adapter: adapter,
        }
    }

    pub fn insert(&mut self, key: String, value: String) {
        self.adapter.insert(key, value);
    }

    pub fn get(&mut self, key: String) -> Option<String> {
        self.adapter.get(key)
    }

    pub fn delete(&mut self, key: String) -> bool {
        self.adapter.delete(key)
    }

    pub fn list_keys(&self) -> Vec<String> {
        self.adapter.list_keys()
    }
}
