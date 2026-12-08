use std::{collections::VecDeque, time::Duration};

use crossterm::event::{self, KeyEvent};
use rand::seq::IndexedRandom;
use ratatui::{Frame, layout, style, symbols, widgets};

use super::Game;

pub struct Snake {
    body: VecDeque<(u16, u16)>,
    dir: Direction,
    next_dir: Direction,
    food: Vec<(u16, u16)>,
}

#[derive(PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn opposite(&self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

const WIDTH: u16 = 20;
const HEIGHT: u16 = 20;

impl Game for Snake {
    fn update(&mut self) {
        self.dir = match self.next_dir {
            Direction::Up if self.dir != Direction::Down => Direction::Up,
            Direction::Down if self.dir != Direction::Up => Direction::Down,
            Direction::Left if self.dir != Direction::Right => Direction::Left,
            Direction::Right if self.dir != Direction::Left => Direction::Right,
            _ => return,
        };

        if let Some(head) = self.body.front() {
            let mut new = *head;
            match self.dir {
                Direction::Up if new.1 > 0 => new.1 -= 1,
                Direction::Down if new.1 < HEIGHT - 1 => new.1 += 1,
                Direction::Left if new.0 > 0 => new.0 -= 1,
                Direction::Right if new.0 < WIDTH - 1 => new.0 += 1,
                _ => return,
            }
            self.body.push_front(new);

            if let Some(index) = self.food.iter().position(|x| x == &new) {
                let free_cells: Vec<_> = (0..WIDTH)
                    .flat_map(|x| (0..HEIGHT).map(move |y| (x, y)))
                    .filter(|pos| !self.body.contains(pos) && !self.food.contains(pos))
                    .collect();

                if let Some(&new_food) = free_cells.choose(&mut rand::rng()) {
                    self.food[index] = new_food;
                } else {
                    self.food.swap_remove(index);
                }
            } else {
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
        let dir = match key.code {
            event::KeyCode::Up | event::KeyCode::Char('k') => Direction::Up,
            event::KeyCode::Down | event::KeyCode::Char('j') => Direction::Down,
            event::KeyCode::Left | event::KeyCode::Char('h') => Direction::Left,
            event::KeyCode::Right | event::KeyCode::Char('l') => Direction::Right,
            _ => return,
        };

        if dir != self.dir && dir != self.dir.opposite() {
            self.next_dir = dir;
        }
    }

    fn get_tick_rate(&self) -> Duration {
        Duration::from_millis(1000 / 10)
    }
}

impl Snake {
    pub fn new() -> Self {
        Self {
            body: VecDeque::from(vec![(WIDTH / 2, HEIGHT / 2)]),
            dir: Direction::Right,
            next_dir: Direction::Right,
            food: (0..3)
                .map(|_| (rand::random_range(0..WIDTH), rand::random_range(0..HEIGHT)))
                .collect(),
        }
    }
}
