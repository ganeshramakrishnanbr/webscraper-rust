use futures::stream::{self, StreamExt};
use std::path::Path;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use crate::error::Result;

pub struct ConcurrentDownloader {
    client: reqwest::Client,
    max_concurrent: usize,
    download_dir: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct DownloadResult {
    pub url: String,
    pub local_path: String,
    pub size: u64,
    pub success: bool,
    pub error: Option<String>,
}

impl ConcurrentDownloader {
    pub fn new(max_concurrent: usize, download_dir: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            max_concurrent,
            download_dir,
        }
    }

    pub async fn download_files(&self, urls: Vec<String>) -> Vec<DownloadResult> {
        // Create download directory
        tokio::fs::create_dir_all(&self.download_dir).await.ok();

        stream::iter(urls)
            .map(|url| self.download_single_file(url))
            .buffer_unordered(self.max_concurrent)
            .collect()
            .await
    }

    async fn download_single_file(&self, url: String) -> DownloadResult {
        let filename = self.extract_filename(&url);
        let local_path = format!("{}/{}", self.download_dir, filename);

        match self.download_to_file(&url, &local_path).await {
            Ok(size) => DownloadResult {
                url,
                local_path,
                size,
                success: true,
                error: None,
            },
            Err(e) => DownloadResult {
                url,
                local_path,
                size: 0,
                success: false,
                error: Some(e.to_string()),
            },
        }
    }

    async fn download_to_file(&self, url: &str, path: &str) -> Result<u64> {
        let response = self.client.get(url).send().await?;
        let bytes = response.bytes().await?;
        
        let mut file = File::create(path).await?;
        file.write_all(&bytes).await?;
        
        Ok(bytes.len() as u64)
    }

    fn extract_filename(&self, url: &str) -> String {
        url::Url::parse(url)
            .ok()
            .and_then(|u| u.path_segments())
            .and_then(|segments| segments.last())
            .and_then(|name| if name.is_empty() { None } else { Some(name) })
            .unwrap_or("downloaded_file")
            .to_string()
    }
}