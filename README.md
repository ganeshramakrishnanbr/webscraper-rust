# Web Scraper

A high-performance, concurrent web scraper built in Rust that can extract data from multiple websites simultaneously while respecting rate limits and robots.txt files.

## Features

- 🚀 **Concurrent Processing**: Scrape multiple URLs simultaneously
- 🎯 **Smart Rate Limiting**: Per-domain rate limiting to avoid being blocked
- 🤖 **Robots.txt Compliance**: Automatically checks and respects robots.txt rules
- 📁 **Multiple Output Formats**: Export to JSON, CSV, or SQLite database
- ⬇️ **Parallel Downloads**: Download images and files concurrently
- ⚡ **High Performance**: Built with Rust and async/await for maximum efficiency
- 🛡️ **Error Resilience**: Graceful error handling and retry mechanisms
- 🎛️ **Configurable**: Flexible configuration options

## Installation

### From Source

```bash
git clone <repository-url>
cd web-scraper
cargo build --release
```

The binary will be available at `target/release/web-scraper`.

## Quick Start

### Basic Web Scraping

```bash
# Scrape a single website
web-scraper scrape -u "https://example.com"

# Scrape multiple websites
web-scraper scrape -u "https://example.com,https://news.com" -c 5 -r 2

# Export to different formats
web-scraper scrape -u "https://example.com" -o json -f results
web-scraper scrape -u "https://example.com" -o csv -f results
web-scraper scrape -u "https://example.com" -o sqlite -f results
```

### File Downloads

```bash
# Download files concurrently
web-scraper download -u "https://example.com/image.jpg,https://example.com/document.pdf" -D ./downloads

# Adjust concurrency
web-scraper download -u "https://example.com/file1.jpg" -c 3 -D ./downloads
```

### Configuration

```bash
# Generate a default configuration file
web-scraper config -o scraper_config.json
```

## Command Reference

### `scrape` - Web Scraping

Extract data from websites and save to various formats.

```bash
web-scraper scrape [OPTIONS]
```

**Options:**
- `-u, --urls <URLS>`: Comma-separated list of URLs to scrape (required)
- `-c, --concurrent <NUM>`: Maximum concurrent requests (default: 10)
- `-r, --rate-limit <NUM>`: Requests per second per domain (default: 1)
- `-o, --output <FORMAT>`: Output format: json, csv, sqlite (default: json)
- `-f, --file <PATH>`: Output file path (default: scraped_data)

**Examples:**
```bash
# Basic scraping with JSON output
web-scraper scrape -u "https://example.com"

# High-speed scraping with rate limiting
web-scraper scrape -u "https://site1.com,https://site2.com" -c 20 -r 5

# Export to CSV
web-scraper scrape -u "https://example.com" -o csv -f my_data

# Export to SQLite database
web-scraper scrape -u "https://example.com" -o sqlite -f database
```

### `download` - File Downloads

Download files from URLs concurrently.

```bash
web-scraper download [OPTIONS]
```

**Options:**
- `-u, --urls <URLS>`: Comma-separated list of URLs to download (required)
- `-D, --dir <PATH>`: Download directory (default: ./downloads)
- `-c, --concurrent <NUM>`: Maximum concurrent downloads (default: 5)

**Examples:**
```bash
# Download images
web-scraper download -u "https://example.com/image.jpg" -D ./images

# Bulk download with custom concurrency
web-scraper download -u "https://site.com/file1.pdf,https://site.com/file2.pdf" -c 10
```

### `config` - Configuration

Generate configuration files.

```bash
web-scraper config [OPTIONS]
```

**Options:**
- `-o, --output <PATH>`: Output path for config file (default: scraper_config.json)

## Configuration

The scraper can be configured via JSON files. Generate a default configuration:

```bash
web-scraper config -o my_config.json
```

Example configuration:
```json
{
  "max_concurrent": 10,
  "requests_per_second": 1,
  "timeout_seconds": 30,
  "user_agent": "Mozilla/5.0 (compatible; RustScraper/1.0)",
  "retry_attempts": 3,
  "download_dir": "./downloads"
}
```

## Data Output

### JSON Format
```json
[
  {
    "url": "https://example.com",
    "title": "Example Domain",
    "text": "This domain is for use in illustrative examples...",
    "links": ["https://www.iana.org/domains/example"],
    "images": ["https://example.com/logo.png"],
    "timestamp": "2024-01-15T10:30:00Z"
  }
]
```

### CSV Format
```csv
url,title,text_preview,links_count,images_count,timestamp
https://example.com,Example Domain,This domain is for use in illustrative examples...,1,1,2024-01-15T10:30:00Z
```

### SQLite Database
The scraper creates a relational database with the following tables:
- `scraped_data`: Main data table
- `scraped_links`: Links found on each page
- `scraped_images`: Images found on each page

## Performance

### Benchmarks
- **Concurrent Requests**: Efficiently handles 50+ simultaneous connections
- **Rate Limiting**: Precise per-domain rate limiting
- **Memory Usage**: <100MB for typical workloads
- **Throughput**: 100+ pages per minute (depending on target sites)

### Optimization Tips
1. **Adjust Concurrency**: Use `-c` flag to optimize for your system and target sites
2. **Rate Limiting**: Balance `-r` flag between speed and respectfulness
3. **Network**: Ensure stable internet connection for best performance
4. **Target Sites**: Some sites may have their own rate limiting

## Error Handling

The scraper includes comprehensive error handling:

- **Network Errors**: Automatic retries with exponential backoff
- **Parsing Errors**: Graceful handling of malformed HTML
- **Rate Limiting**: Automatic delay when rate limits are hit
- **File System**: Safe file operations with error recovery

## Robots.txt Compliance

The scraper automatically:
- Fetches and parses robots.txt files
- Respects crawl delays
- Skips disallowed URLs
- Caches robots.txt data for efficiency

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Troubleshooting

### Common Issues

**"Rate limit exceeded"**
- Reduce the `-r` rate limit value
- Check if the target site has aggressive rate limiting

**"Connection timeout"**
- Check internet connectivity
- Some sites may block automated requests
- Try reducing concurrency with `-c`

**"Permission denied" for downloads**
- Ensure download directory exists and is writable
- Check disk space availability

**"Invalid URL" errors**
- Verify URLs are properly formatted
- Use comma separation for multiple URLs, no spaces

### Debug Mode

For detailed logging, set the `RUST_LOG` environment variable:

```bash
RUST_LOG=debug web-scraper scrape -u "https://example.com"
```

## Examples

See the `examples/` directory for complete usage examples:
- `news_scraper.rs`: Scraping news articles
- `image_downloader.rs`: Bulk image downloading
- `product_scraper.rs`: E-commerce data extraction

## Support

For issues and questions:
1. Check existing GitHub issues
2. Create a new issue with detailed information
3. Include error messages and configuration used