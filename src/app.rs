use std::fmt;
use std::time::Duration;

use crossterm::event;
use ratatui::{Frame, layout, text, widgets};

use crate::games::{FlappyBird, Game, Game2048, Snake, Tetris};
use crate::widgets::Menu;

#[derive(Clone, Copy)]
enum MainMenu {
    Snake,
    FlappyBird,
    Game2048,
    Tetris,
    Exit,
}

impl fmt::Display for MainMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MainMenu::Snake => write!(f, "Snake"),
            MainMenu::FlappyBird => write!(f, "Flappy Bird"),
            MainMenu::Game2048 => write!(f, "2048"),
            MainMenu::Tetris => write!(f, "Tetris"),
            MainMenu::Exit => write!(f, "Exit"),
        }
    }
}

impl MainMenu {
    pub fn desc(&self) -> &'static str {
        match self {
            Self::Snake => {
                "Classic Snake. Move with arrows or hjkl, eat apples, and avoid hitting walls or yourself."
            }
            Self::FlappyBird => {
                "Flappy Bird. Press Space or Up to flap and jump through the gaps between pipes."
            }
            Self::Game2048 => {
                "2048. Slide tiles using arrows or hjkl to merge matching numbers and reach 2048."
            }
            Self::Tetris => {
                "Tetris. Rotate and move blocks with arrows or hkl and drop them using Space to clear horizontal lines."
            }
            Self::Exit => "Quit and return to the terminal.",
        }
    }
}

pub struct App {
    pub quit: bool,
    menu: Menu<MainMenu>,
    game: Option<Box<dyn Game>>,
}

impl App {
    pub fn new() -> Self {
        Self {
            quit: false,
            menu: Menu::new(vec![
                MainMenu::Snake,
                MainMenu::FlappyBird,
                MainMenu::Game2048,
                MainMenu::Tetris,
                MainMenu::Exit,
            ]),
            game: None,
        }
    }

    pub fn handle_events(&mut self) -> std::io::Result<()> {
        if event::poll(Duration::from_millis(0))? {
            if let event::Event::Key(key) = event::read()? {
                if key.kind == event::KeyEventKind::Press {
                    match key.code {
                        event::KeyCode::Char('q') | event::KeyCode::Esc => {
                            if self.game.is_some() {
                                self.game = None;
                            } else {
                                self.quit = true;
                            }
                        }
                        _ => {
                            if let Some(game) = &mut self.game {
                                game.input(key);
                            } else if let Some(action) = self.menu.handle_key(key) {
                                match action {
                                    MainMenu::Snake => self.game = Some(Box::new(Snake::new())),
                                    MainMenu::FlappyBird => {
                                        self.game = Some(Box::new(FlappyBird::new()))
                                    }
                                    MainMenu::Game2048 => {
                                        self.game = Some(Box::new(Game2048::new()))
                                    }
                                    MainMenu::Tetris => self.game = Some(Box::new(Tetris::new())),
                                    MainMenu::Exit => self.quit = true,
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
        if let Some(game) = &mut self.game {
            game.render(frame);
        } else {
            let menu_block = widgets::Block::bordered()
                .border_type(widgets::BorderType::Rounded)
                .title(" TermGames ")
                .title_bottom(
                    text::Line::from(" ↓/↑/j/k navigate, ENTER select, ESC/q exit ").centered(),
                )
                .padding(widgets::Padding::horizontal(1));
            let menu_area = layout::Rect {
                x: 0,
                y: 0,
                width: frame.area().width / 2,
                height: frame.area().height,
            };
            self.menu.render(frame, menu_block.inner(menu_area));
            frame.render_widget(menu_block, menu_area);

            let info = widgets::Paragraph::new(self.menu.selected().map_or("", MainMenu::desc))
                .wrap(widgets::Wrap { trim: true })
                .block(
                    widgets::Block::bordered()
                        .border_type(widgets::BorderType::Rounded)
                        .title(" Info ")
                        .padding(widgets::Padding::horizontal(1)),
                );
            let info_area = layout::Rect {
                x: frame.area().width / 2,
                y: 0,
                width: frame.area().width / 2,
                height: frame.area().height,
            };
            frame.render_widget(info, info_area);
        }
    }

    pub fn update(&mut self) {
        if let Some(game) = &mut self.game {
            game.update();
        }
    }

    pub fn get_tick_rate(&self) -> Duration {
        if let Some(game) = &self.game {
            game.get_tick_rate()
        } else {
            Duration::from_millis(1000 / 30)
        }
    }
}
