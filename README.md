# 🌾 Harvest - Terminal RSS Reader & Downloader

A fast, modular terminal RSS feed reader with integrated downloads using `curl`. Perfect for tracking feeds and downloading items directly from your terminal.

**Features:**
- 📡 Add, delete, and manage RSS feeds
- 🔄 Smart feed caching (1-hour TTL)
- ⬇️ Download items with `curl` directly to disk
- ⚙️ Configurable download directory
- 🎨 Color-coded terminal UI
- ⌨️ Keyboard-driven navigation
- 📝 TOML configuration files

## Quick Start

### Build

```bash
cargo build --release
./target/release/harvest
```

### Basic Usage

1. **Start the app:**
   ```bash
   cargo run --release
   ```

2. **Add a feed:**
   - Press `i` to enter input mode
   - Type: `add <url> <title>`
   - Press `Enter`

3. **List feeds:**
   - Press `i` and type: `list`
   - Press `Enter`

4. **Fetch a feed:**
   - Navigate to a feed with `↑↓`
   - Press `Enter` to fetch items

5. **Download an item:**
   - Navigate to an item with `↑↓`
   - Press `Enter` to download

## Installation

### Prerequisites

- Rust 1.70+
- `curl` command-line tool
- Terminal with color support

### From Source

```bash
git clone <repository>
cd harvest
cargo build --release
./target/release/harvest
```

## Configuration

Harvest reads configuration from TOML files in order of priority:

### Config File Locations

1. **~/.harvestrc** (highest priority)
2. **~/.config/harvest/harvestrc** (XDG compliant)
3. **~/Downloads** (default if no config found)

### Configuration Format

Create `~/.harvestrc`:

```toml
# Directory where items will be downloaded to
download_dir = "~/Downloads"
```

### Example Configurations

**For anime/torrent downloads:**
```toml
download_dir = "~/media/anime"
```

**For organized media:**
```toml
download_dir = "/mnt/media/downloads"
```

**Absolute paths work too:**
```toml
download_dir = "/var/downloads"
```

## Usage Guide

### Keyboard Shortcuts

#### Normal Mode (Feed List)
| Key | Action |
|-----|--------|
| `↑↓` | Navigate between feeds |
| `Enter` | Fetch items from selected feed |
| `i` | Enter input mode (type commands) |
| `ESC` | Back to normal mode |
| `q` / `Ctrl+C` | Quit |

#### Items Mode (Feed Items)
| Key | Action |
|-----|--------|
| `↑↓` | Navigate between items |
| `Enter` | Download selected item |
| `i` | Enter input mode |
| `ESC` | Back to feeds list |

#### Input Mode
| Key | Action |
|-----|--------|
| `Enter` | Execute command |
| `ESC` | Cancel and back to normal |
| `Backspace` | Delete character |

### Commands

All commands are entered in input mode by pressing `i`.

#### Add Feed
```
add <url> <title>
```
Add a new RSS feed.

**Example:**
```
add https://www.tokyotosho.info/rss.php TokyoTosho
add https://nyaa.si/?page=rss Nyaa
```

#### Delete Feed
```
del <id>
delete <id>
```
Delete a feed by its ID.

**Example:**
```
del 1
delete 2
```

#### List Feeds
```
list
```
Show all configured feeds with their IDs and URLs.

**Output Example:**
```
Total feeds: 2
  [1] TokyoTosho -> https://www.tokyotosho.info/rss.php
  [2] Nyaa -> https://nyaa.si/?page=rss
```

#### Fetch Feed
```
fetch <feed_id>
```
Manually fetch items from a feed. Note: Feeds are cached for 1 hour.

**Example:**
```
fetch 1
```

#### Help
```
help
```
Show all available commands and their usage.

#### Quit
```
quit
exit
```
Exit the application.

## How It Works

### Feed Management
- Feeds are stored persistently in `~/.local/share/harvest/feeds.json`
- Each feed has a unique ID for reference

### Feed Caching
- Items are cached locally for 1 hour
- Cache is stored in `~/.local/share/harvest/cache/`
- Prevents excessive downloads and bandwidth usage
- Cache persists between application restarts

### Downloading
- Items are downloaded using `curl -L -o <filename> <url>`
- The `-L` flag follows HTTP redirects (important for many feeds)
- The `-o` flag saves to the configured download directory
- Filename is automatically extracted from the URL
- Full path is shown in the output panel

### Download Directory
- Created automatically if it doesn't exist
- Supports both relative (~) and absolute paths
- Respects configuration file settings

## UI Layout

```
┌─────────────────────────────────────────────────────────────────┐
│ Harvest RSS Reader                                              │
├─────────────────────────────────────────────────────────────────┤
│ Left Panel          │  Right Panel          │ Bottom Output     │
│ ───────────────     │ ────────────────────  │ ──────────────    │
│ Feeds List:         │ Feed Items:           │ Messages & Status │
│                     │                       │                   │
│ • Feed 1            │ • Item 1 Title        │ ⬇ Downloading... │
│ • Feed 2 (active)   │ • Item 2 Title (>>)   │ ✓ Downloaded     │
│ • Feed 3            │ • Item 3 Title        │                   │
│                     │ • Item 4 Title        │                   │
│                     │ ...                   │                   │
├─────────────────────────────────────────────────────────────────┤
│ i: input | ↑↓: navigate | Enter: select | ESC: back | q: quit  │
└─────────────────────────────────────────────────────────────────┘
```

## Architecture

### Modules

#### `main.rs`
Entry point and module declarations.

#### `app.rs`
Core application state and logic:
- AppState struct holding all app data
- Keyboard event handling
- View mode management (Feeds/Items)
- Input handling

#### `config.rs`
Configuration file loading:
- TOML file parsing
- Multi-location search
- Default fallback
- Path expansion

#### `feeds.rs`
Feed management:
- FeedStore for managing feeds
- Persistence to disk
- Feed addition/deletion

#### `fetcher.rs`
RSS feed fetching:
- HTTP requests to feeds
- Feed parsing
- PHP endpoint compatibility

#### `cache.rs`
Feed caching system:
- 1-hour TTL
- Local file storage
- Cache invalidation

#### `ui.rs`
Terminal UI rendering:
- Ratatui-based UI
- Color-coded borders and text
- Scrollable panels
- Status messages

#### `terminal.rs`
Terminal event handling:
- Crossterm for raw terminal access
- Keyboard input capture
- Raw mode management

#### `commands.rs`
Command processing:
- `add`, `del`, `list`, `fetch`
- `help`, `quit`
- Error messages and validation

## Data Storage

### Feeds Database
Location: `~/.local/share/harvest/feeds.json`

JSON format with feed list:
```json
{
  "feeds": [
    {
      "id": 1,
      "url": "https://www.tokyotosho.info/rss.php",
      "title": "TokyoTosho"
    }
  ]
}
```

### Feed Cache
Location: `~/.local/share/harvest/cache/`

Files:
- `feed_{id}_{timestamp}.json` - Cached feed items

### Configuration
Location: `~/.harvestrc` or `~/.config/harvest/harvestrc`

Format: TOML
```toml
download_dir = "~/Downloads"
```

## Performance

- **Feed fetching:** Parallel requests with Tokio
- **Rendering:** 60 FPS terminal UI with Ratatui
- **Caching:** 1-hour TTL reduces bandwidth
- **Binary size:** ~15 MB (release build)

## Compatibility

### Tested With
- Linux (Ubuntu, Fedora, Arch)
- macOS
- Tested with various RSS sources including:
  - TokyoTosho (PHP-based feeds)
  - Standard RSS 2.0 feeds
  - Atom feeds
  - Private tracker feeds

### Known Limitations
- Windows support pending (curl available, terminal handling needed)
- UTF-8 character boundaries in long titles (fixed)
- PHP endpoints require proper User-Agent headers (handled)

## Troubleshooting

### App crashes when viewing a feed

**Issue:** Character encoding problems with multi-byte UTF-8 characters

**Solution:** Fixed in v0.1.0+. Update your version:
```bash
cargo build --release
```

### Downloads going to wrong directory

**Issue:** Download directory not specified in config

**Solution:** Create `~/.harvestrc`:
```toml
download_dir = "~/Downloads"
```

### Feeds not updating

**Issue:** Cache is still valid (1-hour TTL)

**Solution:** Wait an hour, or delete the cache manually:
```bash
rm -rf ~/.local/share/harvest/cache/
```

### curl command not found

**Issue:** `curl` not installed on system

**Solution:** Install curl:
```bash
# Ubuntu/Debian
sudo apt install curl

# macOS
brew install curl

# Fedora
sudo dnf install curl

# Arch
sudo pacman -S curl
```

### Permission denied on download

**Issue:** No write permission to download directory

**Solution:** Create directory with proper permissions:
```bash
mkdir -p ~/Downloads
chmod 755 ~/Downloads
```

## Development

### Building
```bash
# Debug build
cargo build

# Release build
cargo build --release

# Check for issues
cargo check

# Run tests
cargo test
```

### Testing
```bash
# Run all tests
cargo test

# Run tests for specific module
cargo test config::

# Run with output
cargo test -- --nocapture
```

### Code Structure
```
src/
├── main.rs       # Entry point
├── app.rs        # Core application logic
├── config.rs     # Configuration loading
├── feeds.rs      # Feed management
├── fetcher.rs    # RSS fetching
├── cache.rs      # Caching system
├── ui.rs         # Terminal UI
├── terminal.rs   # Terminal handling
└── commands.rs   # Command processing
```

## Contributing

Contributions welcome! Areas for improvement:

- [ ] More configuration options
- [ ] Advanced filtering
- [ ] Feed categories
- [ ] Search functionality

## License

MIT License - See LICENSE file for details

## Changelog

### v0.1.0
- ✅ Basic feed management (add/delete/list)
- ✅ RSS feed fetching with caching
- ✅ Terminal UI with color support
- ✅ Curl-based downloads
- ✅ Configuration file support
- ✅ 1-hour feed cache
- ✅ UTF-8 character boundary fixes
- ✅ PHP endpoint compatibility

### Planned Features
- [ ] Feed categories
- [ ] Search/filter items
- [ ] Download queue management
- [ ] Feed statistics
- [ ] Custom download naming
- [ ] Feed update notifications
- [ ] Batch operations
- [ ] Feed health monitoring

## Support

For issues, questions, or suggestions:

1. Check the Troubleshooting section above
2. Review existing documentation
3. Create an issue with:
   - Error message or behavior description
   - Terminal output (RUST_BACKTRACE=1)
   - Configuration being used
   - Feed URL if applicable

## FAQ

### Q: Can I use this with private trackers?
**A:** Yes, if they provide an RSS feed URL. The app will fetch and cache the feed normally.

### Q: Does this store my credentials?
**A:** No. URLs are stored as-is. If your feed URL contains credentials, they're stored locally in your feeds.json file.

### Q: Can I download to a network drive?
**A:** Yes, just point `download_dir` to the mount point:
```toml
download_dir = "/mnt/nas/downloads"
```

### Q: How do I see what's downloading?
**A:** Check the output panel on the right. You'll see:
- `⬇ Downloading: [Title]...`
- `✓ Downloaded: [Title]... -> /path/to/file`
- `✗ Download failed: [error]`

### Q: Can I cancel a download?
**A:** Not while it's in progress. However, you can delete the incomplete file manually while curl is running.

### Q: What if the download is interrupted?
**A:** Curl will stop and you'll see an error message. Re-select the item and try again.

### Q: Can I download multiple items at once?
**A:** Currently downloads happen one at a time. Queuing is a planned feature.

---

**Made with ❤️ for RSS enthusiasts and media archivists**

For the latest updates and information, visit the repository.
