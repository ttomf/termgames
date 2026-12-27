use std::time::Duration;

use crossterm::event::{self, KeyEvent};
use ratatui::{layout, prelude::Frame, style, symbols, text, widgets};

use super::Game;

pub struct Tetris {
    grid: [[Option<Tile>; 10]; 20],
    falling: Option<Piece>,
    lose: bool,
    score: u32,
    instant_fall: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    I,
    J,
    L,
    O,
    S,
    T,
    Z,
}

impl Tile {
    fn get_color(&self) -> style::Color {
        match self {
            Tile::I => style::Color::Cyan,
            Tile::J => style::Color::Blue,
            Tile::L => style::Color::White,
            Tile::O => style::Color::Yellow,
            Tile::S => style::Color::Green,
            Tile::T => style::Color::Magenta,
            Tile::Z => style::Color::Red,
        }
    }
}

#[derive(Clone, Copy)]
struct Piece {
    kind: Tile,
    x: u8,
    y: u8,
    rotation: u8,
}

impl Piece {
    fn get_tiles(&self) -> [(i8, i8); 4] {
        let base: [(i8, i8); 4] = match self.kind {
            Tile::I => [(-1, 0), (0, 0), (1, 0), (2, 0)],
            Tile::J => [(-1, -1), (-1, 0), (0, 0), (1, 0)],
            Tile::L => [(1, -1), (-1, 0), (0, 0), (1, 0)],
            Tile::O => [(0, 0), (1, 0), (0, 1), (1, 1)],
            Tile::S => [(0, 0), (1, 0), (-1, 1), (0, 1)],
            Tile::T => [(0, -1), (-1, 0), (0, 0), (1, 0)],
            Tile::Z => [(-1, 0), (0, 0), (0, 1), (1, 1)],
        };

        base.map(|(x, y)| {
            let rotated = match self.rotation % 4 {
                1 => (-y, x),
                2 => (-x, -y),
                3 => (y, -x),
                _ => (x, y),
            };

            (self.x as i8 + rotated.0, self.y as i8 + rotated.1)
        })
    }
}

impl Game for Tetris {
    fn update(&mut self) {
        if self.lose {
            return;
        }
        if let Some(falling) = &mut self.falling {
            if falling.get_tiles().iter().any(|tile| {
                tile.1 >= 0
                    && (tile.1 == 19 || self.grid[tile.1 as usize + 1][tile.0 as usize].is_some())
            }) {
                for tile in falling.get_tiles() {
                    if tile.1 >= 0 {
                        self.grid[tile.1 as usize][tile.0 as usize] = Some(falling.kind);
                    } else {
                        self.lose = true;
                    }
                }
                let mut lines = 0;
                for y in 0..20 {
                    if self.grid[y].iter().all(|tile| tile.is_some()) {
                        for above_y in (1..=y).rev() {
                            self.grid[above_y] = self.grid[above_y - 1];
                        }
                        self.grid[0].fill(None);
                        lines += 1;
                    }
                }
                self.score += match lines {
                    1 => 100,
                    2 => 300,
                    3 => 500,
                    4 => 800,
                    _ => 0,
                };
                self.falling = None;
                self.instant_fall = false;
            } else {
                falling.y += 1;
            }
        } else {
            let kinds = [
                Tile::I,
                Tile::J,
                Tile::L,
                Tile::O,
                Tile::S,
                Tile::T,
                Tile::Z,
            ];
            self.falling = Some(Piece {
                kind: kinds[rand::random_range(0..7)],
                x: 5,
                y: 0,
                rotation: rand::random_range(0..4),
            });
        }
        if self.instant_fall {
            self.update();
        }
    }

    fn render(&self, frame: &mut Frame) {
        for (y, row) in self.grid.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if let Some(tile) = tile {
                    if let Some(cell) = frame
                        .buffer_mut()
                        .cell_mut((1 + (x as u16) * 2, 1 + (y as u16)))
                    {
                        cell.set_symbol(symbols::shade::EMPTY);
                        cell.set_bg(tile.get_color());
                    }
                    if let Some(cell) = frame
                        .buffer_mut()
                        .cell_mut((1 + (x as u16) * 2 + 1, 1 + (y as u16)))
                    {
                        cell.set_symbol(symbols::shade::EMPTY);
                        cell.set_bg(tile.get_color());
                    }
                }
            }
        }

        if let Some(falling) = &self.falling {
            for tile in falling.get_tiles() {
                if tile.0 < 0 || tile.0 >= 10 || tile.1 < 0 || tile.1 >= 20 {
                    continue;
                }
                if let Some(cell) = frame
                    .buffer_mut()
                    .cell_mut((1 + (tile.0 as u16) * 2, 1 + (tile.1 as u16)))
                {
                    cell.set_symbol(symbols::shade::EMPTY);
                    cell.set_bg(falling.kind.get_color());
                }
                if let Some(cell) = frame
                    .buffer_mut()
                    .cell_mut((1 + (tile.0 as u16) * 2 + 1, 1 + (tile.1 as u16)))
                {
                    cell.set_symbol(symbols::shade::EMPTY);
                    cell.set_bg(falling.kind.get_color());
                }
            }
        }

        frame.render_widget(
            widgets::Block::bordered()
                .title(String::from(" Score: ") + &self.score.to_string() + " ")
                .title_bottom(text::Line::from(" ESC/q exit ").centered()),
            layout::Rect {
                x: 0,
                y: 0,
                width: 2 * self.grid[0].len() as u16 + 2,
                height: self.grid.len() as u16 + 2,
            },
        );
        if self.lose {
            frame.render_widget(
                widgets::Paragraph::new("\nYou lost\nEnter: retry")
                    .centered()
                    .block(
                        widgets::Block::default().style(
                            style::Style::default()
                                .bg(style::Color::Red)
                                .fg(style::Color::LightYellow),
                        ),
                    ),
                layout::Rect {
                    x: 4,
                    y: 9,
                    width: 14,
                    height: 4,
                },
            );
        }
    }

    fn input(&mut self, key: KeyEvent) {
        if self.lose {
            if key.code == event::KeyCode::Enter {
                *self = Self::new();
            }
            return;
        }

        if let Some(falling) = &mut self.falling {
            let mut new = falling.clone();
            match key.code {
                event::KeyCode::Left | event::KeyCode::Char('h') => new.x = new.x.saturating_sub(1),
                event::KeyCode::Right | event::KeyCode::Char('l') => {
                    new.x = new.x.saturating_add(1).min(10)
                }
                event::KeyCode::Up | event::KeyCode::Char('k') => {
                    new.rotation = (new.rotation + 1) % 4
                }
                event::KeyCode::Char(' ') => {
                    self.instant_fall = true;
                    return;
                }
                _ => return,
            }
            if new.get_tiles().iter().all(|&(x, y)| {
                x >= 0
                    && x < 10
                    && (y < 0 || (y < 20 && self.grid[y as usize][x as usize].is_none()))
            }) {
                *falling = new;
            }
        }
    }

    fn get_tick_rate(&self) -> Duration {
        Duration::from_millis(1000 / 5)
    }
}

impl Tetris {
    pub fn new() -> Self {
        Self {
            grid: [[None; 10]; 20],
            falling: None,
            lose: false,
            score: 0,
            instant_fall: false,
        }
    }
}
