use ratatui::widgets::ListState;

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
}