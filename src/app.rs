use std::fmt;
use std::time::Duration;

use crossterm::event;
use ratatui::style;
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
    pub fn desc(&self) -> text::Line<'static> {
        let key_style = style::Style::default()
            .fg(style::Color::Yellow)
            .add_modifier(style::Modifier::BOLD);
        let title_style = style::Style::default().add_modifier(style::Modifier::BOLD);

        match self {
            Self::Snake => text::Line::from(vec![
                text::Span::styled("Classic Snake. ", title_style),
                text::Span::raw("Move with "),
                text::Span::styled("arrows / hjkl", key_style),
                text::Span::raw(", eat apples, and avoid hitting walls or yourself."),
            ]),
            Self::FlappyBird => text::Line::from(vec![
                text::Span::styled("Flappy Bird. ", title_style),
                text::Span::raw("Press "),
                text::Span::styled("Space / Up", key_style),
                text::Span::raw(" to flap and jump through the gaps between pipes."),
            ]),
            Self::Game2048 => text::Line::from(vec![
                text::Span::styled("2048. ", title_style),
                text::Span::raw("Slide tiles using "),
                text::Span::styled("arrows / hjkl", key_style),
                text::Span::raw(" to merge matching numbers and reach 2048."),
            ]),
            Self::Tetris => text::Line::from(vec![
                text::Span::styled("Tetris. ", title_style),
                text::Span::raw("Rotate and move blocks with "),
                text::Span::styled("arrows / hkl", key_style),
                text::Span::raw(" and drop them using "),
                text::Span::styled("Space", key_style),
                text::Span::raw(" to clear horizontal lines."),
            ]),
            Self::Exit => text::Line::from("Quit and return to the terminal."),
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

            let info = widgets::Paragraph::new(
                self.menu
                    .selected()
                    .map_or(text::Line::from(""), MainMenu::desc),
            )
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
