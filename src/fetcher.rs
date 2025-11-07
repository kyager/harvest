use reqwest::Client;
use std::time::SystemTime;

use crate::cache::{CachedFeed, CachedItem, FeedCache};
use crate::feeds::Feed;

pub struct FeedFetcher {
    client: Client,
    cache: FeedCache,
}

impl FeedFetcher {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            // Allow redirects (many PHP endpoints redirect)
            .redirect(reqwest::redirect::Policy::limited(10))
            // Add User-Agent for better compatibility with PHP endpoints
            .user_agent("Harvest/1.0 (RSS Reader; +https://github.com)")
            // Gzip compression support
            .gzip(true)
            // Deflate compression support
            .deflate(true)
            // Accept common feed content types
            .build()?;
        
        let cache = FeedCache::new()?;
        
        Ok(FeedFetcher { client, cache })
    }

    pub fn fetch_cached(&self, feed: &Feed) -> Result<CachedFeed, Box<dyn std::error::Error>> {
        // Try to get from cache first
        if let Ok(Some(cached)) = self.cache.get(feed.id) {
            return Ok(cached);
        }

        // If not in cache, try to fetch synchronously
        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(self.fetch_feed_async(feed))
    }

    async fn fetch_feed_async(
        &self,
        feed: &Feed,
    ) -> Result<CachedFeed, Box<dyn std::error::Error>> {
        // Fetch from URL with better error handling
        let response = self.client.get(&feed.url)
            .send()
            .await
            .map_err(|e| format!("Failed to connect to {}: {}", feed.url, e))?;

        // Check status code
        if !response.status().is_success() {
            return Err(format!("HTTP Error {}: {}", response.status(), feed.url).into());
        }

        // Try to get content even if content-type is not perfect
        // (PHP endpoints sometimes have wrong content-type headers)
        let content = response.text().await?;

        // Parse feed - will auto-detect format
        let parsed_feed = feed_rs::parser::parse(content.as_bytes())
            .map_err(|e| format!("Failed to parse feed from {}: {}", feed.url, e))?;

        // Build items safely
        let items: Vec<CachedItem> = parsed_feed
            .entries
            .iter()
            .take(100) // Limit to 100 most recent items
            .filter_map(|entry| {
                // Safely handle each entry - skip on error instead of panicking
                let title = entry.title.as_ref().map(|t| t.content.clone()).unwrap_or_default();
                
                if title.is_empty() {
                    return None; // Skip entries without titles
                }

                // Try to find a valid link - look through all links and take first valid one
                let link = entry
                    .links
                    .iter()
                    .find(|l| !l.href.is_empty())
                    .map(|l| l.href.clone())
                    .or_else(|| {
                        // Fallback: try to extract from description if no link found
                        entry
                            .summary
                            .as_ref()
                            .and_then(|s| {
                                s.content.lines().find(|line| line.contains("http")).map(|s| s.to_string())
                            })
                    });

                let description = entry
                    .summary
                    .as_ref()
                    .map(|s| s.content.clone())
                    .or_else(|| entry.content.as_ref().and_then(|c| {
                        c.body.as_ref().map(|b| b.clone())
                    }));

                let published = entry
                    .published
                    .as_ref()
                    .and_then(|p| p.to_rfc3339().parse::<String>().ok());

                Some(CachedItem {
                    title,
                    link,
                    description,
                    published,
                })
            })
            .collect();

        if items.is_empty() {
            return Err(format!("No items found in feed from {}", feed.url).into());
        }

        let cached_feed = CachedFeed {
            feed_id: feed.id,
            title: parsed_feed.title.as_ref().map(|t| t.content.clone())
                .unwrap_or_else(|| feed.title.clone()),
            items,
            cached_at: SystemTime::now(),
        };

        // Save to cache
        self.cache.set(cached_feed.clone())?;

        Ok(cached_feed)
    }

    pub fn invalidate_cache(&self, feed_id: usize) -> Result<(), Box<dyn std::error::Error>> {
        self.cache.invalidate(feed_id)
    }

    pub fn clear_all_cache(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.cache.clear_all()
    }
}

impl Default for FeedFetcher {
    fn default() -> Self {
        Self::new().expect("Failed to initialize feed fetcher")
    }
}
