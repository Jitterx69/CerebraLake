// src/config.rs
use serde::{Deserialize, Serialize};
use std::{fs, io::Read};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    pub path: String,
    pub batch_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub storage: StorageConfig,
}

impl AppConfig {
    pub fn load() -> Result<Self, std::io::Error> {
        let mut file = fs::File::open("config.json")?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        let config: AppConfig = serde_json::from_str(&contents).unwrap();
        Ok(config)
    }
}
