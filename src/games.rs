mod flappy_bird;
mod game_2048;
mod snake;
mod tetris;

use std::time::Duration;

use crossterm::event::KeyEvent;
use ratatui::Frame;

pub use flappy_bird::FlappyBird;
pub use game_2048::Game2048;
pub use snake::Snake;
pub use tetris::Tetris;

pub trait Game {
    fn update(&mut self);
    fn render(&self, frame: &mut Frame);
    fn input(&mut self, key: KeyEvent);
    fn get_tick_rate(&self) -> Duration;
}
