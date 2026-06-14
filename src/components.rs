use ratatui::{Frame, crossterm::event::{Event, KeyEvent}, layout::Rect};

use crate::{storage::AppConfig, tui::{Action, ActionResponse}};

pub mod vault_menu;

pub trait Component {

    fn register_config_handler(&mut self, config: &mut AppConfig) -> anyhow::Result<()> {
        let _ = config; // to appease clippy
        Ok(())
    }

    fn handle_events(&mut self, event: Event) -> anyhow::Result<Option<Action>> {
        let action = match event {
            Event::Key(key_event) => self.handle_key_event(key_event)?,
            _ => None,
        };
        Ok(action)
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> anyhow::Result<Option<Action>> {
        let _ = key; // to appease clippy
        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> anyhow::Result<()> {
        let _ = frame;
        let _ = area;
        Ok(())
    }

    fn update(&mut self, message: &ActionResponse) -> anyhow::Result<()> {
        let _ = message;
        Ok(())
    }
}