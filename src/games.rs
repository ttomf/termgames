mod snake;

use crossterm::event::KeyEvent;
use ratatui::Frame;

pub use snake::Snake;

pub trait Game {
    fn update(&mut self);
    fn render(&self, frame: &mut Frame);
    fn input(&mut self, key: KeyEvent);
}
