use std::fmt;

use crossterm::event;
use ratatui::{Frame, style, widgets};

pub struct Menu<T> {
    items: Vec<T>,
    state: widgets::ListState,
}

impl<T: fmt::Display + Copy> Menu<T> {
    pub fn new(items: Vec<T>) -> Self {
        let mut state = widgets::ListState::default();
        if !items.is_empty() {
            state.select(Some(0));
        }
        Self { items, state }
    }

    pub fn select(&mut self, change: isize) {
        if self.items.is_empty() {
            return;
        }
        let i = match self.state.selected() {
            Some(i) => i.saturating_add_signed(change).min(self.items.len() - 1),
            None => 0,
        };
        self.state.select(Some(i));
    }

    pub fn handle_key(&mut self, key: event::KeyEvent) -> Option<T> {
        match key.code {
            event::KeyCode::Up | event::KeyCode::Char('k') => self.select(-1),
            event::KeyCode::Down | event::KeyCode::Char('j') => self.select(1),
            event::KeyCode::Enter => {
                return self
                    .state
                    .selected()
                    .and_then(|i| self.items.get(i))
                    .copied();
            }
            _ => {}
        }
        None
    }

    pub fn render(&mut self, frame: &mut Frame, area: ratatui::layout::Rect) {
        let list_items: Vec<widgets::ListItem> = self
            .items
            .iter()
            .map(|i| widgets::ListItem::new(i.to_string()))
            .collect();

        let list = widgets::List::new(list_items)
            .highlight_style(style::Style::new().add_modifier(style::Modifier::REVERSED));

        frame.render_stateful_widget(list, area, &mut self.state);
    }

    pub fn selected(&self) -> Option<&T> {
        self.state.selected().and_then(|i| self.items.get(i))
    }
}
