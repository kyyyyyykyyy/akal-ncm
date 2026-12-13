use anyhow::{Context, Result};
use std::env;

#[derive(Debug, Clone)]
pub struct KaggleAuth {
    pub bearer_token: String,
    pub max_ram_buffer_bytes: usize,
}

impl KaggleAuth {
    pub fn from_env() -> Result<Self> {
        let bearer_token = env::var("KAGGLE_TOKEN")
            .context("Variabel KAGGLE_TOKEN belum diatur di .env")?;
        let max_mb: usize = env::var("MAX_RAM_BUFFER_MB")
            .unwrap_or_else(|_| "256".to_string())
            .parse()
            .unwrap_or(256);

        Ok(Self {
            bearer_token,
            max_ram_buffer_bytes: max_mb * 1024 * 1024,
        })
    }
}
