use std::time::Duration;

use crossterm::event;
use ratatui::{layout, style::Stylize, text, widgets};

use super::Game;

pub struct Game2048 {
    grid: [[u8; 4]; 4],
    score: u16,
}

const WIDTH: u16 = 20;
const HEIGHT: u16 = 20;

impl Game for Game2048 {
    fn update(&mut self) {}

    fn render(&self, frame: &mut ratatui::prelude::Frame) {
        for (y, row) in self.grid.iter().enumerate() {
            for (x, num) in row.iter().enumerate() {
                if *num == 0 {
                    continue;
                }

                let area = layout::Rect {
                    x: 2 * WIDTH / 4 * (x as u16) + 1,
                    y: HEIGHT / 4 * (y as u16) + 1,
                    width: 2 * WIDTH / 4,
                    height: HEIGHT / 4,
                };
                let block = widgets::Block::new().black().on_white();
                let center = block
                    .inner(area)
                    .centered_vertically(layout::Constraint::Length(1));

                frame.render_widget(block, area);
                frame.render_widget(text::Line::from((2 << *num).to_string()).centered(), center);
            }
        }
        frame.render_widget(
            widgets::Block::bordered()
                .title(String::from(" Score: ") + &self.score.to_string() + " ")
                .title_bottom(text::Line::from(" ↓/↑/←/→/j/k/h/l move, ESC/q exit").centered()),
            layout::Rect {
                x: 0,
                y: 0,
                width: 2 * WIDTH + 2,
                height: HEIGHT + 2,
            },
        );
    }

    fn input(&mut self, key: crossterm::event::KeyEvent) {
        #[derive(PartialEq, Eq)]
        enum Direction {
            Up,
            Down,
            Left,
            Right,
        }

        let dir = match key.code {
            event::KeyCode::Up | event::KeyCode::Char('k') => Direction::Up,
            event::KeyCode::Down | event::KeyCode::Char('j') => Direction::Down,
            event::KeyCode::Left | event::KeyCode::Char('h') => Direction::Left,
            event::KeyCode::Right | event::KeyCode::Char('l') => Direction::Right,
            _ => return,
        };
    }

    fn get_tick_rate(&self) -> std::time::Duration {
        Duration::from_millis(1000 / 10)
    }
}

impl Game2048 {
    pub fn new() -> Self {
        Self {
            grid: [[0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            score: 0,
        }
    }
}
