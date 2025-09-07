use crate::{error::Result, scraper::ScrapedData};
use csv::Writer;
use std::fs::File;
use serde::Serialize;

#[derive(Serialize)]
struct CsvRecord {
    url: String,
    title: String,
    text_preview: String,
    links_count: usize,
    images_count: usize,
    timestamp: String,
}

pub struct CsvExporter;

impl CsvExporter {
    pub fn new() -> Self {
        Self
    }

    pub fn export_data(&self, data: &[Result<ScrapedData>], output_path: &str) -> Result<()> {
        let file = File::create(output_path)?;
        let mut writer = Writer::from_writer(file);

        for result in data {
            if let Ok(scraped_data) = result {
                let record = self.scraped_data_to_csv_record(scraped_data);
                writer.serialize(&record).map_err(|e| {
                    crate::error::ScraperError::Io(std::io::Error::new(
                        std::io::ErrorKind::Other,
                        e.to_string(),
                    ))
                })?;
            }
        }

        writer.flush()?;
        tracing::info!("Exported data to CSV: {}", output_path);
        Ok(())
    }

    pub fn export_single(&self, data: &ScrapedData, output_path: &str) -> Result<()> {
        let file = File::create(output_path)?;
        let mut writer = Writer::from_writer(file);

        let record = self.scraped_data_to_csv_record(data);
        writer.serialize(&record).map_err(|e| {
            crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            ))
        })?;

        writer.flush()?;
        Ok(())
    }

    pub fn append_data(&self, data: &ScrapedData, output_path: &str) -> Result<()> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(output_path)?;
        
        let mut writer = Writer::from_writer(file);
        let record = self.scraped_data_to_csv_record(data);
        
        writer.serialize(&record).map_err(|e| {
            crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            ))
        })?;

        writer.flush()?;
        Ok(())
    }

    fn scraped_data_to_csv_record(&self, data: &ScrapedData) -> CsvRecord {
        CsvRecord {
            url: data.url.clone(),
            title: data.title.clone().unwrap_or_else(|| "No Title".to_string()),
            text_preview: data.text.chars().take(200).collect::<String>(),
            links_count: data.links.len(),
            images_count: data.images.len(),
            timestamp: data.timestamp.to_rfc3339(),
        }
    }
}