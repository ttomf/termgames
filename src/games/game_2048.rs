use std::time::Duration;

use crossterm::event::{self, KeyEvent};
use rand::{RngExt, seq::IndexedRandom};
use ratatui::{
    layout,
    prelude::Frame,
    style::{self, Stylize},
    text, widgets,
};

use super::Game;

pub struct Game2048 {
    grid: [[u8; 4]; 4],
    score: u32,
    lose: bool,
}

const WIDTH: u16 = 20;
const HEIGHT: u16 = 20;

impl Game for Game2048 {
    fn update(&mut self) {}

    fn render(&self, frame: &mut Frame) {
        for (y, row) in self.grid.iter().enumerate() {
            for (x, &num) in row.iter().enumerate() {
                if num == 0 {
                    continue;
                }

                let area = layout::Rect {
                    x: 2 * WIDTH / 4 * (x as u16) + 1,
                    y: HEIGHT / 4 * (y as u16) + 1,
                    width: 2 * WIDTH / 4,
                    height: HEIGHT / 4,
                };
                let block = widgets::Block::new().black().bg(match num {
                    1..=2 => style::Color::LightYellow,
                    3..=5 => style::Color::LightRed,
                    6..=10 => style::Color::LightBlue,
                    11..=15 => style::Color::LightGreen,
                    _ => style::Color::White,
                });
                let center = block
                    .inner(area)
                    .centered_vertically(layout::Constraint::Length(1));

                frame.render_widget(block, area);
                frame.render_widget(text::Line::from((1 << num).to_string()).centered(), center);
            }
        }
        frame.render_widget(
            widgets::Block::bordered()
                .title(String::from(" Score: ") + &self.score.to_string() + " ")
                .title_bottom(text::Line::from(" ESC/q exit ").centered()),
            layout::Rect {
                x: 0,
                y: 0,
                width: 2 * WIDTH + 2,
                height: HEIGHT + 2,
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
                    x: WIDTH - 6,
                    y: HEIGHT / 2 - 1,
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

        let (vertical, reverse) = match key.code {
            event::KeyCode::Up | event::KeyCode::Char('k') => (true, false),
            event::KeyCode::Down | event::KeyCode::Char('j') => (true, true),
            event::KeyCode::Left | event::KeyCode::Char('h') => (false, false),
            event::KeyCode::Right | event::KeyCode::Char('l') => (false, true),
            _ => return,
        };

        let old_grid = self.grid;

        for i in 0..4 {
            let mut line: Vec<_> = (0..4)
                .map(|j| {
                    if vertical {
                        self.grid[j][i]
                    } else {
                        self.grid[i][j]
                    }
                })
                .filter(|&x| x != 0)
                .collect();

            if reverse {
                line.reverse();
            }

            for j in 0..line.len().saturating_sub(1) {
                if line[j] == line[j + 1] {
                    line[j] += 1;
                    line[j + 1] = 0;
                    self.score += 1 << line[j];
                }
            }

            line.retain(|&x| x != 0);
            line.resize(4, 0);

            if reverse {
                line.reverse();
            }

            for j in 0..4 {
                if vertical {
                    self.grid[j][i] = line[j];
                } else {
                    self.grid[i][j] = line[j];
                }
            }
        }

        if self.grid != old_grid {
            self.add_tile();

            self.lose = true;
            for i in 0..4 {
                if self.grid[i].contains(&0) {
                    self.lose = false;
                    break;
                }
                for j in 0..3 {
                    if self.grid[i][j] == self.grid[i][j + 1]
                        || self.grid[j][i] == self.grid[j + 1][i]
                    {
                        self.lose = false;
                        break;
                    }
                }
            }
        }
    }

    fn get_tick_rate(&self) -> Duration {
        Duration::from_millis(1000 / 10)
    }
}

impl Game2048 {
    pub fn new() -> Self {
        let mut game = Self {
            grid: [[0; 4]; 4],
            score: 0,
            lose: false,
        };
        game.add_tile();
        game.add_tile();
        game
    }

    fn add_tile(&mut self) {
        let mut empty = Vec::new();
        for row in 0..4 {
            for column in 0..4 {
                if self.grid[row][column] == 0 {
                    empty.push((row, column));
                }
            }
        }

        let mut rng = rand::rng();
        if let Some(&(row, column)) = empty.choose(&mut rng) {
            self.grid[row][column] = if rng.random_bool(0.9) { 1 } else { 2 };
        }
    }
}
