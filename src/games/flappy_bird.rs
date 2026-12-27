use std::{collections::VecDeque, time::Duration};

use crossterm::event::{self, KeyEvent};
use ratatui::{layout, prelude::Frame, style, symbols, text, widgets};

use super::Game;

pub struct FlappyBird {
    height: f64,
    velocity: f64,
    pipes: VecDeque<Pipe>,
    score: u16,
    lose: bool,
}

struct Pipe {
    gap: u16,
    pos: u16,
}

const WIDTH: u16 = 20;
const HEIGHT: u16 = 20;

impl Game for FlappyBird {
    fn update(&mut self) {
        if self.lose {
            return;
        }

        self.height += self.velocity;
        self.velocity -= 0.5;
        if self
            .pipes
            .iter()
            .last()
            .is_none_or(|pipe| pipe.pos < WIDTH - 10)
        {
            self.pipes.push_back(Pipe {
                gap: rand::random_range(3..HEIGHT - 3),
                pos: WIDTH,
            });
        }
        self.pipes.retain_mut(|pipe| {
            if pipe.pos == 4 {
                self.score += 1;
            }
            if pipe.pos >= 1 {
                pipe.pos -= 1;
                true
            } else {
                false
            }
        });
        if self.pipes.iter().any(|pipe| {
            pipe.pos == 4
                && (pipe.gap + 2 < (self.height as u16) || (self.height as u16) < pipe.gap - 2)
        }) || (self.height as u16) < 1
            || (self.height as u16) > HEIGHT - 1
        {
            self.lose = true;
        }
    }

    fn render(&self, frame: &mut Frame) {
        let y = HEIGHT - (self.height.round() as u16).clamp(1, HEIGHT);
        if let Some(cell) = frame.buffer_mut().cell_mut((1 + 4 * 2, 1 + y)) {
            cell.set_symbol(symbols::shade::EMPTY);
            cell.set_bg(style::Color::Yellow);
        }
        if let Some(cell) = frame.buffer_mut().cell_mut((1 + 4 * 2 + 1, 1 + y)) {
            cell.set_symbol("o");
            cell.set_fg(style::Color::Black);
            cell.set_bg(style::Color::Yellow);
        }

        for pipe in &self.pipes {
            for y in 0..HEIGHT {
                if pipe.gap + 2 >= y && y >= pipe.gap - 2 {
                    continue;
                }
                let y = HEIGHT - y;
                if let Some(cell) = frame.buffer_mut().cell_mut((1 + pipe.pos * 2, y)) {
                    cell.set_symbol(symbols::shade::EMPTY);
                    cell.set_bg(style::Color::Green);
                }
                if let Some(cell) = frame.buffer_mut().cell_mut((1 + pipe.pos * 2 + 1, y)) {
                    cell.set_symbol(symbols::shade::EMPTY);
                    cell.set_bg(style::Color::Green);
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

        if key.code == event::KeyCode::Char(' ') || key.code == event::KeyCode::Up {
            self.velocity = 1.75;
        }
    }

    fn get_tick_rate(&self) -> Duration {
        Duration::from_millis(1000 / 10)
    }
}

impl FlappyBird {
    pub fn new() -> Self {
        Self {
            height: (HEIGHT / 2) as f64,
            velocity: 0.0,
            pipes: VecDeque::new(),
            score: 0,
            lose: false,
        }
    }
}
