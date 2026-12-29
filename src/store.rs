use std::collections::HashMap;
use tokio::sync::Mutex;

#[derive(Default)]
pub struct KeyValueStore {
    pub map: Mutex<HashMap<String, String>>,
}

impl KeyValueStore {
    pub async fn set(&self, key: String, value: String) -> anyhow::Result<()> {
        {
            let mut map = self.map.lock().await;
            map.insert(key, value);
        }
        self.save("data.json").await?; // Save data to file after each SET operation
        Ok(())
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        self.map.lock().await.get(key).cloned()
    }

    pub async fn delete(&self, key: &str) -> anyhow::Result<bool> {
        let removed = {
            let mut map = self.map.lock().await;
            map.remove(key).is_some()
        };
        if removed {
            self.save("data.json").await?; // Save data to file after each DELETE operation
        }
        Ok(removed)
    }
}
