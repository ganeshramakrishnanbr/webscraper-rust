mod config;
mod error;
mod scraper;
mod downloader;
mod storage;

use clap::{Parser, Subcommand};
use config::ScraperConfig;
use scraper::WebScraper;
use downloader::ConcurrentDownloader;
use storage::{JsonExporter, CsvExporter, DatabaseExporter};

#[derive(Parser)]
#[command(name = "web-scraper")]
#[command(about = "A concurrent web scraper built in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scrape websites and extract data
    Scrape {
        /// URLs to scrape
        #[arg(short, long, value_delimiter = ',')]
        urls: Vec<String>,
        
        /// Maximum concurrent requests
        #[arg(short, long, default_value = "10")]
        concurrent: usize,
        
        /// Requests per second per domain
        #[arg(short, long, default_value = "1")]
        rate_limit: u32,
        
        /// Output format (json, csv, sqlite)
        #[arg(short, long, default_value = "json")]
        output: String,
        
        /// Output file path
        #[arg(short = 'f', long, default_value = "scraped_data")]
        file: String,
    },
    /// Download files from URLs
    Download {
        /// URLs to download
        #[arg(short, long, value_delimiter = ',')]
        urls: Vec<String>,
        
        /// Download directory
        #[arg(short = 'D', long, default_value = "./downloads")]
        dir: String,
        
        /// Maximum concurrent downloads
        #[arg(short, long, default_value = "5")]
        concurrent: usize,
    },
    /// Generate a default configuration file
    Config {
        /// Output path for config file
        #[arg(short, long, default_value = "scraper_config.json")]
        output: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Scrape { urls, concurrent, rate_limit, output, file } => {
            let mut config = ScraperConfig::default();
            config.max_concurrent = concurrent;
            config.requests_per_second = rate_limit;
            
            let scraper = WebScraper::new(&config);
            let results = scraper.scrape_urls(urls).await;
            
            // Handle output format
            match output.as_str() {
                "json" => {
                    let exporter = JsonExporter::new();
                    let output_path = format!("{}.json", file);
                    exporter.export_data(&results, &output_path).await?;
                    println!("✓ Data exported to: {}", output_path);
                }
                "csv" => {
                    let exporter = CsvExporter::new();
                    let output_path = format!("{}.csv", file);
                    exporter.export_data(&results, &output_path)?;
                    println!("✓ Data exported to: {}", output_path);
                }
                "sqlite" => {
                    let db_path = format!("{}.db", file);
                    let exporter = DatabaseExporter::new(&format!("sqlite://{}", db_path)).await?;
                    exporter.export_data(&results).await?;
                    println!("✓ Data exported to database: {}", db_path);
                }
                _ => {
                    eprintln!("Unsupported output format: {}", output);
                    std::process::exit(1);
                }
            }
            
            // Print summary
            let successful = results.iter().filter(|r| r.is_ok()).count();
            let failed = results.len() - successful;
            println!("Scraping completed: {} successful, {} failed", successful, failed);
        }
        Commands::Download { urls, dir, concurrent } => {
            let downloader = ConcurrentDownloader::new(concurrent, dir);
            let results = downloader.download_files(urls).await;
            
            for result in results {
                if result.success {
                    println!("✓ Downloaded: {} -> {} ({} bytes)", 
                             result.url, result.local_path, result.size);
                } else {
                    eprintln!("✗ Failed: {} - {}", 
                              result.url, result.error.unwrap_or_default());
                }
            }
        }
        Commands::Config { output } => {
            let config = ScraperConfig::default();
            config.save_to_file(&output)?;
            println!("✓ Default configuration saved to: {}", output);
        }
    }
    
    Ok(())
}
