use reqwest::Client;
use governor::{Quota, RateLimiter, state::{InMemoryState, NotKeyed}};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::{error::{Result, ScraperError}, config::ScraperConfig};

pub struct ScraperClient {
    client: Client,
    rate_limiters: Arc<Mutex<HashMap<String, RateLimiter<NotKeyed, InMemoryState, governor::clock::DefaultClock>>>>,
    default_quota: Quota,
}

impl ScraperClient {
    pub fn new(config: &ScraperConfig) -> Self {
        let client = Client::builder()
            .user_agent(&config.user_agent)
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .expect("Failed to create HTTP client");

        let default_quota = Quota::per_second(
            std::num::NonZeroU32::new(config.requests_per_second)
                .unwrap_or_else(|| std::num::NonZeroU32::new(1).unwrap())
        );

        Self {
            client,
            rate_limiters: Arc::new(Mutex::new(HashMap::new())),
            default_quota,
        }
    }

    pub async fn get_with_rate_limit(&self, url: &str) -> Result<reqwest::Response> {
        let parsed_url = url::Url::parse(url)?;
        let domain = parsed_url.domain()
            .ok_or_else(|| ScraperError::Parse("No domain found in URL".to_string()))?;

        // Get or create rate limiter for this domain
        let mut limiters = self.rate_limiters.lock().await;
        let limiter = limiters.entry(domain.to_string())
            .or_insert_with(|| RateLimiter::direct(self.default_quota));

        // Wait for rate limit
        limiter.until_ready().await;

        // Make the request
        let response = self.client.get(url).send().await?;
        
        if !response.status().is_success() {
            return Err(ScraperError::Http(reqwest::Error::from(
                response.error_for_status().unwrap_err()
            )));
        }

        Ok(response)
    }
}