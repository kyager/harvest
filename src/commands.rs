use crate::app::AppState;

pub fn process_command(app: &mut AppState, command: &str) {
    let parts: Vec<&str> = command.trim().split_whitespace().collect();

    if parts.is_empty() {
        return;
    }

    match parts[0] {
        "add" => handle_add(app, &parts),
        "del" | "delete" => handle_delete(app, &parts),
        "list" => handle_list(app, &parts),
        "fetch" => handle_fetch(app, &parts),
        "clear" => handle_clear(app),
        "help" => handle_help(app),
        "quit" | "exit" => {
            app.should_quit = true;
            app.add_message("Exiting...".to_string());
        }
        _ => {
            app.add_message(format!("Unknown command: '{}'. Type 'help' for commands.", parts[0]));
        }
    }
}

fn handle_add(app: &mut AppState, parts: &[&str]) {
    if parts.len() < 3 {
        app.add_message("Usage: add <url> <title>".to_string());
        return;
    }

    let url = parts[1].to_string();
    let title = parts[2..].join(" ");

    app.feeds.add_feed(url.clone(), title.clone());
    app.add_message(format!("✓ Added feed: {} ({})", title, url));

    if let Err(e) = app.save_feeds() {
        app.add_message(format!("⚠ Failed to save feeds: {}", e));
    }
}

fn handle_delete(app: &mut AppState, parts: &[&str]) {
    if parts.len() < 2 {
        app.add_message("Usage: del <id>".to_string());
        return;
    }

    match parts[1].parse::<usize>() {
        Ok(id) => {
            if app.feeds.delete_feed(id) {
                app.add_message(format!("✓ Deleted feed with id: {}", id));
                if let Err(e) = app.save_feeds() {
                    app.add_message(format!("⚠ Failed to save feeds: {}", e));
                }
                if let Err(e) = app.fetcher.invalidate_cache(id) {
                    app.add_message(format!("⚠ Failed to invalidate cache: {}", e));
                }
            } else {
                app.add_message(format!("✗ Feed with id {} not found", id));
            }
        }
        Err(_) => {
            app.add_message("✗ Invalid feed id. Must be a number.".to_string());
        }
    }
}

fn handle_list(app: &mut AppState, _parts: &[&str]) {
    let feeds = app.feeds.list_feeds();
    if feeds.is_empty() {
        app.add_message("No feeds configured yet.".to_string());
    } else {
        app.add_message(format!("Total feeds: {}", feeds.len()));
        for feed in feeds {
            app.add_message(format!("  [{}] {} -> {}", feed.id, feed.title, feed.url));
        }
    }
}

fn handle_fetch(app: &mut AppState, parts: &[&str]) {
    if parts.len() < 2 {
        app.add_message("Usage: fetch <feed_id>".to_string());
        return;
    }

    match parts[1].parse::<usize>() {
        Ok(feed_id) => {
            app.fetch_selected_feed(feed_id);
        }
        Err(_) => {
            app.add_message("✗ Invalid feed id. Must be a number.".to_string());
        }
    }
}

fn handle_clear(app: &mut AppState) {
    match app.fetcher.clear_all_cache() {
        Ok(_) => {
            app.add_message("✓ Cache cleared successfully".to_string());
        }
        Err(e) => {
            app.add_message(format!("✗ Failed to clear cache: {}", e));
        }
    }
}

fn handle_help(app: &mut AppState) {
    app.add_message("Harvest RSS Reader - Available Commands:".to_string());
    app.add_message("  add <url> <title>    Add a new RSS feed".to_string());
    app.add_message("  del <id>             Delete a feed by ID".to_string());
    app.add_message("  list                 List all feeds".to_string());
    app.add_message("  fetch <id>           Fetch items from a feed (cached 1hr)".to_string());
    app.add_message("  clear                Clear all cached feed data".to_string());
    app.add_message("  help                 Show this help message".to_string());
    app.add_message("  quit                 Exit the application".to_string());
}
