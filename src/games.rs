mod flappy_bird;
mod snake;

use std::time::Duration;

use crossterm::event::KeyEvent;
use ratatui::Frame;

pub use flappy_bird::FlappyBird;
pub use snake::Snake;

pub trait Game {
    fn update(&mut self);
    fn render(&self, frame: &mut Frame);
    fn input(&mut self, key: KeyEvent);
    fn get_tick_rate(&self) -> Duration;
}
