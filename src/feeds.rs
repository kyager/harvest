use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Feed {
    pub id: usize,
    pub url: String,
    pub title: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FeedStore {
    feeds: Vec<Feed>,
    next_id: usize,
}

impl FeedStore {
    pub fn new() -> Self {
        FeedStore {
            feeds: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add_feed(&mut self, url: String, title: String) -> Feed {
        let feed = Feed {
            id: self.next_id,
            url,
            title,
        };
        self.feeds.push(feed.clone());
        self.next_id += 1;
        feed
    }

    pub fn delete_feed(&mut self, id: usize) -> bool {
        let initial_len = self.feeds.len();
        self.feeds.retain(|f| f.id != id);
        self.feeds.len() < initial_len
    }

    pub fn list_feeds(&self) -> Vec<Feed> {
        self.feeds.clone()
    }

    pub fn get_feed(&self, id: usize) -> Option<Feed> {
        self.feeds.iter().find(|f| f.id == id).cloned()
    }

    pub fn save(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if path.exists() {
            let json = fs::read_to_string(path)?;
            Ok(serde_json::from_str(&json)?)
        } else {
            Ok(FeedStore::new())
        }
    }
}

impl Default for FeedStore {
    fn default() -> Self {
        Self::new()
    }
}
