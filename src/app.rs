use crossterm::event;
use ratatui::{Frame, widgets};

pub struct App {
    pub quit: bool,
}

impl App {
    pub fn new() -> App {
        App { quit: false }
    }

    pub fn handle_events(&mut self) -> std::io::Result<()> {
        if let event::Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Char('q') | event::KeyCode::Esc => self.quit = true,
                _ => {}
            }
        }

        Ok(())
    }

    pub fn render(&self, frame: &mut Frame) {
        let widget = widgets::Block::bordered().title("TermGames");

        frame.render_widget(widget, frame.area());
    }
}
