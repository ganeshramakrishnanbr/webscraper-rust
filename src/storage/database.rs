use crate::{error::Result, scraper::ScrapedData};
use sqlx::{SqlitePool, Row};

pub struct DatabaseExporter {
    pool: SqlitePool,
}

impl DatabaseExporter {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = SqlitePool::connect(database_url).await
            .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            )))?;

        let exporter = Self { pool };
        exporter.create_tables().await?;
        Ok(exporter)
    }

    async fn create_tables(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS scraped_data (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                url TEXT NOT NULL UNIQUE,
                title TEXT,
                text TEXT,
                links_count INTEGER,
                images_count INTEGER,
                timestamp TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS scraped_links (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                scraped_data_id INTEGER,
                link_url TEXT NOT NULL,
                FOREIGN KEY (scraped_data_id) REFERENCES scraped_data (id)
            );

            CREATE TABLE IF NOT EXISTS scraped_images (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                scraped_data_id INTEGER,
                image_url TEXT NOT NULL,
                FOREIGN KEY (scraped_data_id) REFERENCES scraped_data (id)
            );
            "#
        )
        .execute(&self.pool)
        .await
        .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        )))?;

        Ok(())
    }

    pub async fn export_data(&self, data: &[Result<ScrapedData>]) -> Result<()> {
        for result in data {
            if let Ok(scraped_data) = result {
                self.insert_scraped_data(scraped_data).await?;
            }
        }

        tracing::info!("Exported {} records to database", 
                      data.iter().filter(|r| r.is_ok()).count());
        Ok(())
    }

    pub async fn insert_scraped_data(&self, data: &ScrapedData) -> Result<i64> {
        let mut tx = self.pool.begin().await
            .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            )))?;

        // Insert main data
        let row = sqlx::query(
            r#"
            INSERT INTO scraped_data (url, title, text, links_count, images_count, timestamp)
            VALUES (?, ?, ?, ?, ?, ?)
            RETURNING id
            "#
        )
        .bind(&data.url)
        .bind(&data.title)
        .bind(&data.text)
        .bind(data.links.len() as i32)
        .bind(data.images.len() as i32)
        .bind(data.timestamp.to_rfc3339())
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        )))?;

        let scraped_data_id: i64 = row.get("id");

        // Insert links
        for link in &data.links {
            sqlx::query(
                "INSERT INTO scraped_links (scraped_data_id, link_url) VALUES (?, ?)"
            )
            .bind(scraped_data_id)
            .bind(link)
            .execute(&mut *tx)
            .await
            .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            )))?;
        }

        // Insert images
        for image in &data.images {
            sqlx::query(
                "INSERT INTO scraped_images (scraped_data_id, image_url) VALUES (?, ?)"
            )
            .bind(scraped_data_id)
            .bind(image)
            .execute(&mut *tx)
            .await
            .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            )))?;
        }

        tx.commit().await
            .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            )))?;

        Ok(scraped_data_id)
    }

    pub async fn get_scraped_data(&self, url: &str) -> Result<Option<ScrapedData>> {
        let row = sqlx::query(
            "SELECT url, title, text, timestamp FROM scraped_data WHERE url = ?"
        )
        .bind(url)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        )))?;

        if let Some(row) = row {
            let scraped_data_id: i64 = row.get("id");
            
            // Get links
            let links_rows = sqlx::query(
                "SELECT link_url FROM scraped_links WHERE scraped_data_id = ?"
            )
            .bind(scraped_data_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            )))?;

            let links: Vec<String> = links_rows.iter()
                .map(|row| row.get("link_url"))
                .collect();

            // Get images
            let images_rows = sqlx::query(
                "SELECT image_url FROM scraped_images WHERE scraped_data_id = ?"
            )
            .bind(scraped_data_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| crate::error::ScraperError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            )))?;

            let images: Vec<String> = images_rows.iter()
                .map(|row| row.get("image_url"))
                .collect();

            Ok(Some(ScrapedData {
                url: row.get("url"),
                title: row.get("title"),
                text: row.get("text"),
                links,
                images,
                timestamp: chrono::DateTime::parse_from_rfc3339(&row.get::<String, _>("timestamp"))
                    .map_err(|e| crate::error::ScraperError::Parse(e.to_string()))?
                    .with_timezone(&chrono::Utc),
            }))
        } else {
            Ok(None)
        }
    }
}