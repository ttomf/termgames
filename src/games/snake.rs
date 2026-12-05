use crossterm::event::KeyEvent;
use ratatui::Frame;

use super::Game;

pub struct Snake;

impl Game for Snake {
    fn update(&mut self) {}

    fn render(&self, frame: &mut Frame) {}

    fn input(&mut self, key: KeyEvent) {}
}

impl Snake {
    pub fn new() -> Self {
        Self {}
    }
}
