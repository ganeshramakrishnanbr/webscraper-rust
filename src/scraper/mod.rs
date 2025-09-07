pub mod client;
pub mod parser;
pub mod robots;

use scraper::{Html, Selector};
use futures::stream::{self, StreamExt};
use crate::{error::Result, config::ScraperConfig};
use self::client::ScraperClient;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScrapedData {
    pub url: String,
    pub title: Option<String>,
    pub text: String,
    pub links: Vec<String>,
    pub images: Vec<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub struct WebScraper {
    client: ScraperClient,
    max_concurrent: usize,
}

impl WebScraper {
    pub fn new(config: &ScraperConfig) -> Self {
        Self {
            client: ScraperClient::new(config),
            max_concurrent: config.max_concurrent,
        }
    }

    pub async fn scrape_urls(&self, urls: Vec<String>) -> Vec<Result<ScrapedData>> {
        stream::iter(urls)
            .map(|url| self.scrape_single_url(url))
            .buffer_unordered(self.max_concurrent)
            .collect()
            .await
    }

    async fn scrape_single_url(&self, url: String) -> Result<ScrapedData> {
        tracing::info!("Scraping: {}", url);

        let response = self.client.get_with_rate_limit(&url).await?;
        let html_content = response.text().await?;
        let document = Html::parse_document(&html_content);

        // Extract data using CSS selectors
        let title = document
            .select(&Selector::parse("title").unwrap())
            .next()
            .map(|el| el.text().collect::<String>().trim().to_string());

        let text = document
            .select(&Selector::parse("p").unwrap())
            .map(|el| el.text().collect::<String>())
            .collect::<Vec<_>>()
            .join(" ");

        let links: Vec<String> = document
            .select(&Selector::parse("a[href]").unwrap())
            .filter_map(|el| el.value().attr("href"))
            .map(|href| self.resolve_url(&url, href))
            .filter_map(Result::ok)
            .collect();

        let images: Vec<String> = document
            .select(&Selector::parse("img[src]").unwrap())
            .filter_map(|el| el.value().attr("src"))
            .map(|src| self.resolve_url(&url, src))
            .filter_map(Result::ok)
            .collect();

        Ok(ScrapedData {
            url,
            title,
            text,
            links,
            images,
            timestamp: chrono::Utc::now(),
        })
    }

    fn resolve_url(&self, base: &str, relative: &str) -> Result<String> {
        let base_url = url::Url::parse(base)?;
        let resolved = base_url.join(relative)?;
        Ok(resolved.to_string())
    }
}