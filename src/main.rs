mod app;
mod cache;
mod commands;
mod config;
mod feeds;
mod fetcher;
mod terminal;
mod ui;

use app::AppState;
use terminal::TerminalHandler;
use std::panic;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Set up panic handler to save terminal state
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        // Try to restore terminal
        let _ = crossterm::terminal::disable_raw_mode();
        let _ = crossterm::execute!(
            std::io::stdout(),
            crossterm::terminal::LeaveAlternateScreen,
            crossterm::cursor::Show,
        );
        
        // Call default handler
        default_hook(panic_info);
    }));

    let mut app = AppState::new();
    let mut terminal_handler = TerminalHandler::new()?;

    let result = terminal_handler.run(&mut app);
    
    // Ensure cleanup on exit
    let _ = terminal_handler.cleanup();
    
    result
}

