use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedFeed {
    pub feed_id: usize,
    pub title: String,
    pub items: Vec<CachedItem>,
    pub cached_at: SystemTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedItem {
    pub title: String,
    pub link: Option<String>,
    pub description: Option<String>,
    pub published: Option<String>,
}

pub struct FeedCache {
    cache_dir: PathBuf,
    ttl: Duration,
}

impl FeedCache {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let cache_dir = FeedCache::get_cache_dir();
        fs::create_dir_all(&cache_dir)?;
        
        Ok(FeedCache {
            cache_dir,
            ttl: Duration::from_secs(3600), // 1 hour
        })
    }

    pub fn get(&self, feed_id: usize) -> Result<Option<CachedFeed>, Box<dyn std::error::Error>> {
        let path = self.cache_path(feed_id);
        
        if !path.exists() {
            return Ok(None);
        }

        let json = fs::read_to_string(&path)?;
        let cached: CachedFeed = serde_json::from_str(&json)?;

        // Check if cache is still valid
        if let Ok(elapsed) = cached.cached_at.elapsed() {
            if elapsed < self.ttl {
                return Ok(Some(cached));
            }
        }

        // Cache expired, remove it
        let _ = fs::remove_file(&path);
        Ok(None)
    }

    pub fn set(&self, feed: CachedFeed) -> Result<(), Box<dyn std::error::Error>> {
        let path = self.cache_path(feed.feed_id);
        let json = serde_json::to_string_pretty(&feed)?;
        fs::write(&path, json)?;
        Ok(())
    }

    pub fn invalidate(&self, feed_id: usize) -> Result<(), Box<dyn std::error::Error>> {
        let path = self.cache_path(feed_id);
        if path.exists() {
            fs::remove_file(&path)?;
        }
        Ok(())
    }

    pub fn clear_all(&self) -> Result<(), Box<dyn std::error::Error>> {
        if self.cache_dir.exists() {
            fs::remove_dir_all(&self.cache_dir)?;
            fs::create_dir_all(&self.cache_dir)?;
        }
        Ok(())
    }

    fn cache_path(&self, feed_id: usize) -> PathBuf {
        self.cache_dir.join(format!("feed_{}.json", feed_id))
    }

    fn get_cache_dir() -> PathBuf {
        let config_dir = dirs::cache_dir().unwrap_or_else(|| PathBuf::from("."));
        config_dir.join("harvest")
    }
}

impl Default for FeedCache {
    fn default() -> Self {
        Self::new().expect("Failed to initialize cache")
    }
}
