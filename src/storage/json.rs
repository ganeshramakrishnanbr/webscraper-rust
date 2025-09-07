use crate::{error::Result, scraper::ScrapedData};
use std::path::Path;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

pub struct JsonExporter;

impl JsonExporter {
    pub fn new() -> Self {
        Self
    }

    pub async fn export_data(&self, data: &[Result<ScrapedData>], output_path: &str) -> Result<()> {
        let successful_data: Vec<&ScrapedData> = data
            .iter()
            .filter_map(|result| result.as_ref().ok())
            .collect();

        let json_content = serde_json::to_string_pretty(&successful_data)?;
        
        let mut file = File::create(output_path).await?;
        file.write_all(json_content.as_bytes()).await?;

        tracing::info!("Exported {} records to {}", successful_data.len(), output_path);
        Ok(())
    }

    pub async fn export_single(&self, data: &ScrapedData, output_path: &str) -> Result<()> {
        let json_content = serde_json::to_string_pretty(data)?;
        
        let mut file = File::create(output_path).await?;
        file.write_all(json_content.as_bytes()).await?;

        Ok(())
    }

    pub async fn append_data(&self, data: &ScrapedData, output_path: &str) -> Result<()> {
        // Check if file exists and load existing data
        let mut existing_data: Vec<ScrapedData> = if Path::new(output_path).exists() {
            let content = tokio::fs::read_to_string(output_path).await?;
            serde_json::from_str(&content).unwrap_or_else(|_| Vec::new())
        } else {
            Vec::new()
        };

        // Add new data
        existing_data.push(data.clone());

        // Write back to file
        let json_content = serde_json::to_string_pretty(&existing_data)?;
        let mut file = File::create(output_path).await?;
        file.write_all(json_content.as_bytes()).await?;

        Ok(())
    }
}