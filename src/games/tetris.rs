use std::time::Duration;

use crossterm::event::KeyEvent;
use ratatui::{layout, prelude::Frame, style, symbols, text, widgets};

use super::Game;

pub struct Tetris {
    grid: [[Option<Tile>; 10]; 20],
    falling: Option<FallingPiece>,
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

struct FallingPiece {
    kind: Tile,
    x: i32,
    y: i32,
    rotation: u8,
}

impl Game for Tetris {
    fn update(&mut self) {}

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

        frame.render_widget(
            widgets::Block::bordered().title_bottom(text::Line::from(" ESC/q exit ").centered()),
            layout::Rect {
                x: 0,
                y: 0,
                width: 2 * self.grid[0].len() as u16 + 2,
                height: self.grid.len() as u16 + 2,
            },
        );
    }

    fn input(&mut self, key: KeyEvent) {}

    fn get_tick_rate(&self) -> Duration {
        Duration::from_millis(1000 / 10)
    }
}

impl Tetris {
    pub fn new() -> Self {
        Self {
            grid: [[None; 10]; 20],
            falling: None,
        }
    }
}
