use reqwest::Client;
use url::Url;
use crate::error::{Result, ScraperError};

pub struct RobotsChecker {
    client: Client,
    cache: std::collections::HashMap<String, robots_txt::Robots>,
}

impl RobotsChecker {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            cache: std::collections::HashMap::new(),
        }
    }

    pub async fn can_fetch(&mut self, url: &str, user_agent: &str) -> Result<bool> {
        let parsed_url = Url::parse(url)?;
        let domain = parsed_url.domain()
            .ok_or_else(|| ScraperError::Parse("No domain found in URL".to_string()))?;

        // Check cache first
        if let Some(robots) = self.cache.get(domain) {
            return Ok(robots.allowed(user_agent, url));
        }

        // Fetch robots.txt
        let robots_url = format!("{}://{}/robots.txt", parsed_url.scheme(), domain);
        
        match self.fetch_robots_txt(&robots_url).await {
            Ok(robots) => {
                let allowed = robots.allowed(user_agent, url);
                self.cache.insert(domain.to_string(), robots);
                Ok(allowed)
            }
            Err(_) => {
                // If robots.txt is not accessible, assume allowed
                Ok(true)
            }
        }
    }

    async fn fetch_robots_txt(&self, robots_url: &str) -> Result<robots_txt::Robots> {
        let response = self.client.get(robots_url).send().await?;
        
        if !response.status().is_success() {
            return Err(ScraperError::Http(reqwest::Error::from(
                response.error_for_status().unwrap_err()
            )));
        }

        let content = response.text().await?;
        let robots = robots_txt::Robots::from_str_lossy(&content);
        
        Ok(robots)
    }

    pub fn get_crawl_delay(&self, domain: &str, user_agent: &str) -> Option<std::time::Duration> {
        self.cache.get(domain)
            .and_then(|robots| robots.delay(user_agent))
            .map(|delay| std::time::Duration::from_secs(delay.as_secs()))
    }
}