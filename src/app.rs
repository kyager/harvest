use crossterm::event::KeyCode;
use std::path::PathBuf;

use crate::cache::CachedFeed;
use crate::config::Config;
use crate::feeds::FeedStore;
use crate::fetcher::FeedFetcher;

#[derive(Debug, Clone, Copy)]
pub enum InputMode {
    Normal,
    Editing,
}

#[derive(Debug, Clone, Copy)]
pub enum ViewMode {
    Feeds,
    Items,
}

pub struct AppState {
    pub input: String,
    pub messages: Vec<String>,
    pub feeds: FeedStore,
    pub should_quit: bool,
    pub input_mode: InputMode,
    pub view_mode: ViewMode,
    pub selected_feed_index: usize,
    pub feed_scroll_offset: usize,
    pub selected_feed_id: Option<usize>,
    pub cached_feed: Option<CachedFeed>,
    pub selected_item_index: usize,
    pub item_scroll_offset: usize,
    pub message_scroll_offset: usize,
    feeds_path: PathBuf,
    pub fetcher: FeedFetcher,
    pub config: Config,
}

impl AppState {
    pub fn new() -> Self {
        let feeds_path = AppState::get_feeds_path();
        let feeds = FeedStore::load(&feeds_path).unwrap_or_default();
        let fetcher = FeedFetcher::new().unwrap_or_else(|_| FeedFetcher::default());
        let config = Config::load();

        AppState {
            input: String::new(),
            messages: vec!["Welcome to Harvest! Type 'help' for commands.".to_string()],
            feeds,
            should_quit: false,
            input_mode: InputMode::Editing,
            view_mode: ViewMode::Feeds,
            selected_feed_index: 0,
            feed_scroll_offset: 0,
            selected_feed_id: None,
            cached_feed: None,
            selected_item_index: 0,
            item_scroll_offset: 0,
            message_scroll_offset: 0,
            feeds_path,
            fetcher,
            config,
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match self.view_mode {
            ViewMode::Feeds => self.handle_feeds_mode(key),
            ViewMode::Items => self.handle_items_mode(key),
        }
    }

    fn handle_feeds_mode(&mut self, key: KeyCode) {
        match self.input_mode {
            InputMode::Normal => {
                match key {
                    KeyCode::Up => {
                        if self.selected_feed_index > 0 {
                            self.selected_feed_index -= 1;
                            self.update_feed_scroll();
                        }
                    }
                    KeyCode::Down => {
                        let feed_count = self.feeds.list_feeds().len();
                        if self.selected_feed_index < feed_count.saturating_sub(1) {
                            self.selected_feed_index += 1;
                            self.update_feed_scroll();
                        }
                    }
                    KeyCode::Enter => {
                        if let Some(feed) = self.get_selected_feed() {
                            self.fetch_selected_feed(feed.id);
                        }
                    }
                    KeyCode::Char('i') => {
                        self.input_mode = InputMode::Editing;
                    }
                    KeyCode::Esc => {
                        self.should_quit = true;
                    }
                    _ => {}
                }
            }
            InputMode::Editing => self.handle_editing_mode(key),
        }
    }

    fn handle_items_mode(&mut self, key: KeyCode) {
        match key {
            KeyCode::Up => {
                if self.selected_item_index > 0 {
                    self.selected_item_index -= 1;
                    self.update_item_scroll();
                }
            }
            KeyCode::Down => {
                if let Some(cached) = &self.cached_feed {
                    if self.selected_item_index < cached.items.len() - 1 {
                        self.selected_item_index += 1;
                        self.update_item_scroll();
                    }
                }
            }
            KeyCode::Enter => {
                self.download_current_item();
            }
            KeyCode::Esc | KeyCode::Backspace => {
                self.view_mode = ViewMode::Feeds;
                self.selected_item_index = 0;
                self.item_scroll_offset = 0;
            }
            KeyCode::Char('i') => {
                self.input_mode = InputMode::Editing;
            }
            _ => {}
        }
    }

    fn handle_editing_mode(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(c) => self.input.push(c),
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Enter => {
                let command = self.input.clone();
                self.input.clear();
                crate::commands::process_command(self, &command);
                self.input_mode = InputMode::Normal;
            }
            KeyCode::Esc => {
                self.input.clear();
                self.input_mode = InputMode::Normal;
            }
            _ => {}
        }
    }

    pub fn download_current_item(&mut self) {
        if let Some(cached) = &self.cached_feed {
            if self.selected_item_index < cached.items.len() {
                let item = cached.items[self.selected_item_index].clone();
                
                if let Some(link) = &item.link {
                    let title = item.title.clone();
                    let link = link.clone();
                    
                    self.add_message(format!("⬇ Downloading: {}", title));
                    
                    // Extract filename from URL or use title-based default
                    let filename = self.extract_filename_from_url(&link)
                        .unwrap_or_else(|| {
                            // Use sanitized title + detected extension as fallback
                            let sanitized = self.sanitize_filename(&title);
                            match self.detect_extension(&link) {
                                Some(ext) => format!("{}.{}", sanitized, ext),
                                None => format!("{}.torrent", sanitized), // Default to .torrent for torrent feeds
                            }
                        });
                    
                    // Create download directory if it doesn't exist
                    let download_dir = &self.config.download_dir;
                    if let Err(e) = std::fs::create_dir_all(download_dir) {
                        self.add_message(format!("✗ Failed to create download directory: {}", e));
                        return;
                    }
                    
                    // Full path for the download
                    let full_path = download_dir.join(&filename);
                    let full_path_str = full_path.to_string_lossy().to_string();
                    
                    // Use curl to download (with -J to use Content-Disposition filename)
                    match std::process::Command::new("curl")
                        .args(&["-L", "-J", "-o", &full_path_str, &link])
                        .output()
                    {
                        Ok(output) => {
                            if output.status.success() {
                                self.add_message(format!("✓ Downloaded: {} -> {}", title, full_path_str));
                            } else {
                                let error = String::from_utf8_lossy(&output.stderr);
                                self.add_message(format!("✗ Download failed: {}", error));
                            }
                        }
                        Err(e) => {
                            self.add_message(format!("✗ Failed to start curl: {}", e));
                        }
                    }
                } else {
                    self.add_message("✗ Item has no link".to_string());
                }
            }
        }
    }

    fn extract_filename_from_url(&self, url: &str) -> Option<String> {
        // Try to extract filename from URL path
        if let Some(path) = url.split('?').next() {
            if let Some(filename) = path.split('/').last() {
                if !filename.is_empty() {
                    // Check if it looks like a real filename (has extension)
                    if filename.contains('.') && !filename.starts_with('.') {
                        return Some(filename.to_string());
                    }
                }
            }
        }
        None
    }

    fn sanitize_filename(&self, filename: &str) -> String {
        filename
            .chars()
            .map(|c| match c {
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                _ => c,
            })
            .collect::<String>()
            .trim()
            .to_string()
    }

    fn detect_extension(&self, url: &str) -> Option<String> {
        // Extract extension from Content-Disposition header via query params
        // or from URL path if available
        if let Some(path) = url.split('?').next() {
            if let Some(filename) = path.split('/').last() {
                if let Some(ext) = filename.split('.').last() {
                    if !ext.is_empty() && ext.len() <= 10 {
                        return Some(ext.to_string());
                    }
                }
            }
        }
        None
    }

    pub fn set_view_mode_items(&mut self) {
        if self.cached_feed.is_some() {
            self.view_mode = ViewMode::Items;
            self.selected_item_index = 0;
        }
    }

    pub fn get_selected_feed(&self) -> Option<crate::feeds::Feed> {
        self.feeds.list_feeds().get(self.selected_feed_index).cloned()
    }

    pub fn fetch_selected_feed(&mut self, feed_id: usize) {
        if let Some(feed) = self.feeds.get_feed(feed_id) {
            self.add_message(format!("⏳ Fetching feed: {}...", feed.title));
            self.selected_feed_id = Some(feed_id);
            
            // Wrap in catch for any panics
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.fetcher.fetch_cached(&feed)
            }));
            
            match result {
                Ok(Ok(cached_feed)) => {
                    self.cached_feed = Some(cached_feed.clone());
                    self.set_view_mode_items();
                    self.add_message(format!(
                        "✓ Loaded {} items from {} (cached)",
                        cached_feed.items.len(),
                        feed.title
                    ));
                    self.add_message("Use ↑↓ arrows to navigate, Enter to open, ESC to go back".to_string());
                }
                Ok(Err(e)) => {
                    self.add_message(format!("✗ Failed to load feed: {}", e));
                }
                Err(_) => {
                    self.add_message("✗ Feed fetch panicked - please check the feed URL".to_string());
                }
            }
        }
    }

    pub fn add_message(&mut self, message: String) {
        self.messages.push(message);
        if self.messages.len() > 100 {
            self.messages.remove(0);
        }
        // Auto-scroll to show latest message
        self.message_scroll_offset = self.messages.len().saturating_sub(1);
    }

    pub fn save_feeds(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.feeds.save(&self.feeds_path)
    }

    pub fn update_feed_scroll(&mut self) {
        const VIEWPORT_HEIGHT: usize = 10;
        
        if self.selected_feed_index < self.feed_scroll_offset {
            self.feed_scroll_offset = self.selected_feed_index;
        } else if self.selected_feed_index >= self.feed_scroll_offset + VIEWPORT_HEIGHT {
            self.feed_scroll_offset = self.selected_feed_index - VIEWPORT_HEIGHT + 1;
        }
    }

    pub fn update_item_scroll(&mut self) {
        const VIEWPORT_HEIGHT: usize = 10;
        
        if self.selected_item_index < self.item_scroll_offset {
            self.item_scroll_offset = self.selected_item_index;
        } else if self.selected_item_index >= self.item_scroll_offset + VIEWPORT_HEIGHT {
            self.item_scroll_offset = self.selected_item_index - VIEWPORT_HEIGHT + 1;
        }
    }

    fn get_feeds_path() -> PathBuf {
        let config_dir = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        let harvest_dir = config_dir.join("harvest");
        std::fs::create_dir_all(&harvest_dir).ok();
        harvest_dir.join("feeds.json")
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
