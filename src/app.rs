use std::fmt;
use std::time::Duration;

use crossterm::event;
use ratatui::{Frame, text, widgets};

use crate::widgets::Menu;

#[derive(Clone, Copy)]
enum MainMenuAction {
    Play,
    Exit,
}

impl fmt::Display for MainMenuAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MainMenuAction::Play => write!(f, "Play"),
            MainMenuAction::Exit => write!(f, "Exit"),
        }
    }
}

pub struct App {
    pub quit: bool,
    menu: Menu<MainMenuAction>,
}

impl App {
    pub fn new() -> Self {
        Self {
            quit: false,
            menu: Menu::new(vec![MainMenuAction::Play, MainMenuAction::Exit]),
        }
    }

    pub fn handle_events(&mut self) -> std::io::Result<()> {
        if event::poll(Duration::from_millis(50))? {
            if let event::Event::Key(key) = event::read()? {
                if key.kind == event::KeyEventKind::Press {
                    match key.code {
                        event::KeyCode::Char('q') | event::KeyCode::Esc => self.quit = true,
                        _ => {
                            if let Some(action) = self.menu.handle_key(key) {
                                match action {
                                    MainMenuAction::Play => {}
                                    MainMenuAction::Exit => self.quit = true,
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    pub fn render(&mut self, frame: &mut Frame) {
        let block = widgets::Block::bordered()
            .border_type(widgets::BorderType::Rounded)
            .title(" TermGames ")
            .title_bottom(
                text::Line::from(" ↓/↑/j/k navigate, ENTER select, ESC/q exit ").centered(),
            )
            .padding(widgets::Padding::horizontal(1));

        self.menu.render(frame, block.inner(frame.area()));

        frame.render_widget(block, frame.area());
    }
}
