use ratatui::{crossterm::event::{Event, KeyCode, KeyEventKind}, layout::{Constraint, Layout}, style::{Style, Stylize}, text::Line, widgets::{Block, List, ListState}};
use uuid::Uuid;

use crate::{components::Component, storage::{AppConfig, Vault}, tui::{Action, ActionResponse}};

#[derive(Default)]
pub struct VaultMenu {
    pub vault_info: Vec<Vault>,
    pub list_state: ListState,
}

impl VaultMenu {
    pub fn new() -> Self {
        Self::default()
    }

    fn down(&mut self) {
        if self.vault_info.is_empty() {
            return;
        }

        let next = match self.list_state.selected() {
            Some(i) if i + 1 < self.vault_info.len() => i + 1,
            _ => 0,
        };

        self.list_state.select(Some(next));
    }

    fn up(&mut self) {
        if self.vault_info.is_empty() {
            return;
        }

        let prev = match self.list_state.selected() {
            Some(0) | None => self.vault_info.len() - 1,
            Some(i) => i - 1,
        };

        self.list_state.select(Some(prev));
    }
}

impl Component for VaultMenu {
    fn register_config_handler(&mut self, config: &mut AppConfig) -> anyhow::Result<()> {
        // may also be able to remove this function from Component trait
        let mut vaults: Vec<Vault> = vec![];
        let selected_index = match self.list_state.selected() { Some(i) => i, None => 0 };
        let stored_selected = match self.vault_info.get(selected_index) {
            Some(v) => v,
            None => {
                &Vault { vault_name: "not found".to_string(), vault_id: Uuid::new_v4(), vault_key: vec![] }
            }
        };
        for (index, v) in config.client_state.vaults.iter().enumerate() {
            vaults.push(Vault { vault_name: v.0.to_string(), vault_id: v.1.vault_id, vault_key: vec![] });
            if v.1.vault_id == stored_selected.vault_id {
                self.list_state.select(Some(index));
            }
        }
        Ok(())
    }

    fn update(&mut self, message: &ActionResponse) -> anyhow::Result<()> {
        if let ActionResponse::SyncVaults(updated_vaults) = message {
            self.vault_info = updated_vaults.to_vec();
        }
        Ok(())
    }
    

    fn draw(&mut self, frame: &mut ratatui::prelude::Frame, area: ratatui::prelude::Rect) -> anyhow::Result<()> {
        let title = Line::from("Almacen Password Manager".bold());
        let instructions = Line::from(vec![
            "<v>: ".into(),
            "get vaults ".blue().bold(),
            "<c>: ".into(),
            "create vault ".blue().bold(),
        ]);
        let chunks = Layout::vertical([
                    Constraint::Min(0),
                    Constraint::Length(2),
                ]).split(area);
        let vaults: Vec<String> = self.vault_info.clone().into_iter().map(|v| format!("{} {}", v.vault_name, v.vault_id)).collect();
        frame.render_stateful_widget(List::new(vaults).block(Block::bordered().title(title.left_aligned()).title_bottom(instructions.centered())).highlight_style(Style::new().bold()).highlight_symbol("> "), chunks[0], &mut self.list_state);
        Ok(())
    }

    fn handle_events(&mut self, event: ratatui::crossterm::event::Event) -> anyhow::Result<Option<Action>> {
        let action = match event {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Char('v') => return Ok(Some(Action::GetVaults)),
                    KeyCode::Char('q') => return Ok(Some(Action::Exit)),
                    KeyCode::Char('j') => {
                        self.down();
                        return Ok(None);
                    },
                    KeyCode::Char('k') => {
                        self.up();
                        return Ok(None);
                    }
                    _ => None,
                }
            },
            _ => None
        };
        Ok(action)
    }

}