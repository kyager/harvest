use crossterm::event::{self, Event};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

use crate::app::AppState;

pub struct TerminalHandler {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
}

impl TerminalHandler {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        use crossterm::execute;
        use crossterm::terminal::{enable_raw_mode, EnterAlternateScreen};

        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;

        Ok(TerminalHandler { terminal })
    }

    pub fn run(&mut self, app: &mut AppState) -> Result<(), Box<dyn std::error::Error>> {
        loop {
            self.terminal.draw(|f| crate::ui::draw(f, app))?;

            if crossterm::event::poll(std::time::Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    app.handle_key(key.code);
                }
            }

            if app.should_quit {
                break;
            }
        }

        Ok(())
    }

    pub fn cleanup(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        use crossterm::execute;
        use crossterm::terminal::{disable_raw_mode, LeaveAlternateScreen};

        disable_raw_mode()?;
        execute!(self.terminal.backend_mut(), LeaveAlternateScreen)?;
        self.terminal.show_cursor()?;
        Ok(())
    }
}

impl Drop for TerminalHandler {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}
