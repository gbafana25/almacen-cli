use ratatui::{Frame, crossterm::event::{Event, KeyEvent}, layout::Rect};

use crate::{tui::{Action, ActionResponse}};

pub mod vault_menu;
pub mod item_menu;
pub mod remote_source_menu;
pub mod login_menu;

pub trait Component {

    fn handle_events(&mut self, event: Event) -> anyhow::Result<Option<Vec<Action>>> {
        let action = match event {
            Event::Key(key_event) => self.handle_key_event(key_event)?,
            _ => None,
        };
        Ok(action)
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> anyhow::Result<Option<Vec<Action>>> {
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