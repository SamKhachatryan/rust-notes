pub trait PersistAdapter {
    fn insert(&mut self, key: String, value: String);
    fn get(&mut self, key: String) -> Option<String>;
    fn delete(&mut self, key: String) -> bool;
    fn list_keys(&self) -> Vec<String>;
}
