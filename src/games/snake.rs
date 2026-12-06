use crossterm::event::{self, KeyEvent};
use ratatui::{Frame, layout, style, symbols, widgets};
use std::collections::VecDeque;

use super::Game;

pub struct Snake {
    body: VecDeque<(u16, u16)>,
    dir: Direction,
    food: Vec<(u16, u16)>,
}

#[derive(PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

const WIDTH: u16 = 20;
const HEIGHT: u16 = 20;

impl Game for Snake {
    fn update(&mut self) {
        if let Some(head) = self.body.front() {
            let mut new = head.clone();
            match self.dir {
                Direction::Up if new.1 > 0 => new.1 -= 1,
                Direction::Down if new.1 < HEIGHT - 1 => new.1 += 1,
                Direction::Left if new.0 > 0 => new.0 -= 1,
                Direction::Right if new.0 < WIDTH - 1 => new.0 += 1,
                _ => return,
            }
            self.body.push_front(new);
            if !self.food.contains(&new) {
                self.body.pop_back();
            }
        }
    }

    fn render(&self, frame: &mut Frame) {
        for (i, &(x, y)) in self.body.iter().enumerate() {
            let color = if i == 0 {
                style::Color::LightGreen
            } else {
                style::Color::Green
            };

            if let Some(cell) = frame.buffer_mut().cell_mut((1 + x * 2, 1 + y)) {
                cell.set_symbol(symbols::shade::EMPTY);
                cell.set_bg(color);
            }
            if let Some(cell) = frame.buffer_mut().cell_mut((1 + x * 2 + 1, 1 + y)) {
                cell.set_symbol(symbols::shade::EMPTY);
                cell.set_bg(color);
            }
        }
        for &(x, y) in &self.food {
            if let Some(cell) = frame.buffer_mut().cell_mut((1 + x * 2, 1 + y)) {
                cell.set_symbol(symbols::shade::EMPTY);
                cell.set_bg(style::Color::Red);
            }
            if let Some(cell) = frame.buffer_mut().cell_mut((1 + x * 2 + 1, 1 + y)) {
                cell.set_symbol(symbols::shade::EMPTY);
                cell.set_bg(style::Color::Red);
            }
        }

        frame.render_widget(
            widgets::Block::bordered(),
            layout::Rect {
                x: 0,
                y: 0,
                width: 2 * WIDTH + 2,
                height: HEIGHT + 2,
            },
        );
    }

    fn input(&mut self, key: KeyEvent) {
        match key.code {
            event::KeyCode::Up | event::KeyCode::Char('k') if self.dir != Direction::Down => {
                self.dir = Direction::Up;
            }
            event::KeyCode::Down | event::KeyCode::Char('j') if self.dir != Direction::Up => {
                self.dir = Direction::Down;
            }
            event::KeyCode::Left | event::KeyCode::Char('h') if self.dir != Direction::Right => {
                self.dir = Direction::Left;
            }
            event::KeyCode::Right | event::KeyCode::Char('l') if self.dir != Direction::Left => {
                self.dir = Direction::Right;
            }
            _ => {}
        }
    }
}

impl Snake {
    pub fn new() -> Self {
        Self {
            body: VecDeque::from(vec![(5, 5)]),
            dir: Direction::Right,
            food: vec![(10, 10), (10, 11), (10, 12), (10, 13), (10, 14)],
        }
    }
}
