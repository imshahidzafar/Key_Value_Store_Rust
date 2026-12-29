use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Default)]
pub struct Store {
    map: Arc<Mutex<HashMap<String, String>>>,
}   

impl KeyValueStore {
    pub fn new() -> Self {
        KeyValueStore {
            map: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn set(&self, key: String, value: String) {
        let mut map = self.map.lock().await;
        map.insert(key, value);
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        let map = self.map.lock().await;
        map.get(key).cloned()
    }

    pub async fn delete(&self, key: &str) -> bool {
        let mut map = self.map.lock().await;
        map.remove(key).is_some()
    }
}