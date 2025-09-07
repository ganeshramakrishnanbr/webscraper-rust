use scraper::{Html, Selector, ElementRef};
use crate::error::{Result, ScraperError};

pub struct HtmlParser;

impl HtmlParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse_links(&self, html: &str, base_url: &str) -> Result<Vec<String>> {
        let document = Html::parse_document(html);
        let selector = Selector::parse("a[href]")
            .map_err(|e| ScraperError::Parse(format!("Invalid selector: {:?}", e)))?;

        let mut links = Vec::new();
        for element in document.select(&selector) {
            if let Some(href) = element.value().attr("href") {
                match self.resolve_url(base_url, href) {
                    Ok(resolved_url) => links.push(resolved_url),
                    Err(_) => continue, // Skip invalid URLs
                }
            }
        }

        Ok(links)
    }

    pub fn parse_images(&self, html: &str, base_url: &str) -> Result<Vec<String>> {
        let document = Html::parse_document(html);
        let selector = Selector::parse("img[src]")
            .map_err(|e| ScraperError::Parse(format!("Invalid selector: {:?}", e)))?;

        let mut images = Vec::new();
        for element in document.select(&selector) {
            if let Some(src) = element.value().attr("src") {
                match self.resolve_url(base_url, src) {
                    Ok(resolved_url) => images.push(resolved_url),
                    Err(_) => continue, // Skip invalid URLs
                }
            }
        }

        Ok(images)
    }

    pub fn extract_text(&self, html: &str) -> Result<String> {
        let document = Html::parse_document(html);
        let selector = Selector::parse("p, h1, h2, h3, h4, h5, h6, div, span")
            .map_err(|e| ScraperError::Parse(format!("Invalid selector: {:?}", e)))?;

        let text = document
            .select(&selector)
            .map(|element| element.text().collect::<String>())
            .collect::<Vec<_>>()
            .join(" ");

        Ok(text.trim().to_string())
    }

    pub fn extract_title(&self, html: &str) -> Result<Option<String>> {
        let document = Html::parse_document(html);
        let selector = Selector::parse("title")
            .map_err(|e| ScraperError::Parse(format!("Invalid selector: {:?}", e)))?;

        let title = document
            .select(&selector)
            .next()
            .map(|element| element.text().collect::<String>().trim().to_string());

        Ok(title)
    }

    pub fn extract_custom(&self, html: &str, css_selector: &str) -> Result<Vec<String>> {
        let document = Html::parse_document(html);
        let selector = Selector::parse(css_selector)
            .map_err(|e| ScraperError::Parse(format!("Invalid selector: {:?}", e)))?;

        let results = document
            .select(&selector)
            .map(|element| element.text().collect::<String>())
            .collect();

        Ok(results)
    }

    fn resolve_url(&self, base: &str, relative: &str) -> Result<String> {
        let base_url = url::Url::parse(base)?;
        let resolved = base_url.join(relative)?;
        Ok(resolved.to_string())
    }
}