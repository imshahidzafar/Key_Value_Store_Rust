use crate::store::KeyValueStore;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::fs;

#[derive(Serialize, Deserialize)]
pub struct PersistentData {
    pub data: HashMap<String, String>,
}

impl KeyValueStore {
    pub async fn load(&self, path: &str) -> anyhow::Result<()> {
        if !fs::try_exists(path).await? {
            return Ok(());
        }

        let content = fs::read_to_string(path).await?;
        let persisted: PersistentData = serde_json::from_str(&content)?;
        self.map.lock().await.extend(persisted.data);
        Ok(())
    }

    pub async fn save(&self, path: &str) -> anyhow::Result<()> {
        let persisted = {
            let map = self.map.lock().await;
            PersistentData {
                data: map
                    .iter()
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
            }
        };
        let content = serde_json::to_string(&persisted)?;
        fs::write(path, content).await?;
        Ok(())
    }
}
