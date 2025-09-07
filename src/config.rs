use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ScraperConfig {
    pub max_concurrent: usize,
    pub requests_per_second: u32,
    pub timeout_seconds: u64,
    pub user_agent: String,
    pub retry_attempts: u32,
    pub download_dir: String,
}

impl Default for ScraperConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 10,
            requests_per_second: 1,
            timeout_seconds: 30,
            user_agent: "Mozilla/5.0 (compatible; RustScraper/1.0)".to_string(),
            retry_attempts: 3,
            download_dir: "./downloads".to_string(),
        }
    }
}

impl ScraperConfig {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = serde_json::from_str(&content)?;
        Ok(config)
    }
    
    pub fn save_to_file(&self, path: &str) -> anyhow::Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}