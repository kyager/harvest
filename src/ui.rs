use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::app::{AppState, ViewMode};

pub fn draw(f: &mut Frame, app: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(
            [
                Constraint::Min(5),
                Constraint::Percentage(30),
                Constraint::Length(3),
            ]
            .as_ref(),
        )
        .split(f.size());

    match app.view_mode {
        ViewMode::Feeds => draw_feeds_list(f, app, chunks[0]),
        ViewMode::Items => draw_feed_items(f, app, chunks[0]),
    }

    draw_messages(f, app, chunks[1]);
    draw_input(f, app, chunks[2]);
}

fn draw_feeds_list(f: &mut Frame, app: &AppState, area: ratatui::layout::Rect) {
    let feeds = app.feeds.list_feeds();
    let items: Vec<ListItem> = feeds
        .iter()
        .enumerate()
        .map(|(idx, feed)| {
            let is_selected = idx == app.selected_feed_index;
            let cached_indicator = if app.cached_feed.as_ref().map_or(false, |cf| cf.feed_id == feed.id) {
                "✓"
            } else {
                " "
            };
            
            let content = if is_selected {
                format!("▶ [{}] {} [{}]", feed.id, feed.title, cached_indicator)
            } else {
                format!("  [{}] {} [{}]", feed.id, feed.title, cached_indicator)
            };
            
            let style = if is_selected {
                Style::default()
                    .bg(Color::Cyan)
                    .fg(Color::Black)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Yellow)
            };
            
            ListItem::new(content).style(style)
        })
        .skip(app.feed_scroll_offset)
        .collect();

    let scroll_info = format!(" ({}/{}) ", 
        app.selected_feed_index + 1,
        feeds.len()
    );

    // Feeds view is active when not editing
    let is_active = matches!(app.input_mode, crate::app::InputMode::Normal) 
        && matches!(app.view_mode, ViewMode::Feeds);
    
    let border_color = if is_active { Color::Cyan } else { Color::White };
    let title_color = if is_active { Color::Cyan } else { Color::White };

    let list = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color))
            .title(format!(" 🍂 RSS Feeds{} ", scroll_info))
            .title_alignment(Alignment::Center)
            .style(Style::default().fg(title_color)));

    f.render_widget(list, area);
}

fn draw_feed_items(f: &mut Frame, app: &AppState, area: ratatui::layout::Rect) {
    if let Some(cached_feed) = &app.cached_feed {
        let items: Vec<ListItem> = cached_feed
            .items
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                let is_selected = idx == app.selected_item_index;
                let title = if item.title.len() > 240 {
                    // Safely truncate at character boundary (max ~240 bytes for display)
                    let mut s = item.title.clone();
                    s.truncate(240);
                    // Remove any incomplete UTF-8 sequence at the end
                    while !s.is_char_boundary(s.len()) {
                        s.pop();
                    }
                    s + "..."
                } else {
                    item.title.clone()
                };
                
                let content = if is_selected {
                    format!("▶ {}", title)
                } else {
                    format!("  {}", title)
                };
                
                let style = if is_selected {
                    Style::default()
                        .bg(Color::Green)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::LightCyan)
                };
                
                ListItem::new(content).style(style)
            })
            .skip(app.item_scroll_offset)
            .collect();

        let scroll_info = format!(" ({}/{}) ", 
            app.selected_item_index + 1,
            cached_feed.items.len()
        );

        // Items view is active when not editing
        let is_active = matches!(app.input_mode, crate::app::InputMode::Normal) 
            && matches!(app.view_mode, ViewMode::Items);
        
        let border_color = if is_active { Color::Green } else { Color::White };

        let list = List::new(items)
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .title(format!(" 📰 Items from {}{} ", 
                    cached_feed.title, scroll_info))
                .title_alignment(Alignment::Center));

        f.render_widget(list, area);
    } else {
        let para = Paragraph::new("No items loaded")
            .block(Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::White)))
            .style(Style::default().fg(Color::Gray));
        f.render_widget(para, area);
    }
}

fn draw_messages(f: &mut Frame, app: &AppState, area: ratatui::layout::Rect) {
    // Calculate how many lines fit in the visible area (minus border)
    let visible_lines = area.height.saturating_sub(2) as usize;
    
    // Get the messages to display - show the latest ones
    let start_idx = if app.messages.len() > visible_lines {
        app.messages.len() - visible_lines
    } else {
        0
    };
    
    let messages_text = app.messages[start_idx..].join("\n");
    
    let messages = Paragraph::new(messages_text)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::White))
            .title(" 📝 Output ")
            .title_alignment(Alignment::Center))
        .style(Style::default().fg(Color::LightMagenta));
    f.render_widget(messages, area);
}

fn draw_input(f: &mut Frame, app: &AppState, area: ratatui::layout::Rect) {
    let help_text = match app.input_mode {
        crate::app::InputMode::Editing => {
            "add <url> <title> | del <id> | fetch <id> | list | help | quit"
        }
        crate::app::InputMode::Normal => {
            match app.view_mode {
                ViewMode::Items => "↑↓ Navigate | Enter Open | ESC Back | i to type",
                ViewMode::Feeds => "↑↓ Navigate | Enter Fetch | i to type | ESC to quit",
            }
        }
    };

    let title = format!(" 💻 {} ", help_text);

    // Input is active when in editing mode
    let is_active = matches!(app.input_mode, crate::app::InputMode::Editing);
    let border_color = if is_active { Color::LightYellow } else { Color::White };

    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .title(title)
        .title_alignment(Alignment::Center);
    
    let input_style = Style::default().fg(Color::LightYellow);
    
    let input = Paragraph::new(app.input.as_str())
        .block(input_block)
        .style(input_style);
    f.render_widget(input, area);
}
