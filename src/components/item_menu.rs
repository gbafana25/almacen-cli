use ratatui::{crossterm::event::{Event, KeyCode, KeyEventKind}, layout::{Constraint, Layout}, style::{Style, Stylize}, text::Line, widgets::{Block, List, ListState}};

use crate::{components::Component, core::DecryptedVaultItem, tui::ActionResponse};

#[derive(Default)]
pub struct ItemMenu {
    pub item_info: Vec<DecryptedVaultItem>,
    pub list_state: ListState,
}

impl ItemMenu {
    pub fn new() -> Self {
        Self::default()
    }

    fn down(&mut self) {
        if self.item_info.is_empty() {
            return;
        }

        let next = match self.list_state.selected() {
            Some(i) if i + 1 < self.item_info.len() => i + 1,
            _ => 0,
        };

        self.list_state.select(Some(next));
    }

    fn up(&mut self) {
        if self.item_info.is_empty() {
            return;
        }

        let prev = match self.list_state.selected() {
            Some(0) | None => self.item_info.len() - 1,
            Some(i) => i - 1,
        };

        self.list_state.select(Some(prev));
    }
}

impl Component for ItemMenu {
    fn update(&mut self, message: &crate::tui::ActionResponse) -> anyhow::Result<()> {
        if let ActionResponse::SyncItems(items) = message {
            self.item_info = items.to_vec();
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut ratatui::prelude::Frame, area: ratatui::prelude::Rect) -> anyhow::Result<()> {
        let title = Line::from("Almacen Password Manager".bold());
        let chunks = Layout::vertical([
                    Constraint::Min(0),
                    Constraint::Length(2),
                ]).split(area);

        let items: Vec<String> = self.item_info.clone().into_iter().map(|item| format!("{} {}", item.name, item.id)).collect();

        frame.render_stateful_widget(List::new(items).block(Block::bordered().title(title.left_aligned())).highlight_style(Style::new().bold()).highlight_symbol("> "), chunks[0], &mut self.list_state);
        Ok(())
    }

    fn handle_events(&mut self, event: ratatui::crossterm::event::Event) -> anyhow::Result<Option<crate::tui::Action>> {
        let action = match event {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Char('j') => {
                        self.down();
                        return Ok(None);
                    },
                    KeyCode::Char('k') => {
                        self.up();
                        return Ok(None);
                    },
                    _ => None,
                }
            },
            _ => None,
        };
        Ok(action)
    }
}