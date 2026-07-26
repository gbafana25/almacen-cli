use ratatui::{crossterm::event::{Event, KeyCode, KeyEventKind}, layout::{Constraint, Layout}, style::{Style, Stylize}, text::Line, widgets::{Block, List, ListState, Paragraph}};

use crate::{api::RemoteConfig, components::Component, tui::ActionResponse};

#[derive(Default)]
pub struct RemoteSourceMenu {
    pub remote_info: Vec<RemoteConfig>,
    pub current_screen: RemoteSourceScreenMode,
    pub current_remote: RemoteConfig,
    pub list_state: ListState,
}

#[derive(Default)]
pub enum RemoteSourceScreenMode {
    #[default]
    Query,
}

impl RemoteSourceMenu {
    pub fn new() -> Self {
        Self::default()
    }

    fn down(&mut self) {
        if self.remote_info.is_empty() {
            return;
        }

        let next = match self.list_state.selected() {
            Some(i) if i + 1 < self.remote_info.len() => i + 1,
            _ => 0,
        };

        self.list_state.select(Some(next));
    }

    fn up(&mut self) {
        if self.remote_info.is_empty() {
            return;
        }

        let prev = match self.list_state.selected() {
            Some(0) | None => self.remote_info.len() - 1,
            Some(i) => i - 1,
        };

        self.list_state.select(Some(prev));
    }

}

impl Component for RemoteSourceMenu {
    fn update(&mut self, message: &crate::tui::ActionResponse) -> anyhow::Result<()> {
        if let ActionResponse::SyncRemotes(remote_vec, current_remote) = message {
            self.remote_info = remote_vec.to_vec();
            self.current_remote = current_remote.clone();
            if self.remote_info.len() > 0 {
                self.list_state.select(Some(0));
            }
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut ratatui::prelude::Frame, area: ratatui::prelude::Rect) -> anyhow::Result<()> {
        let title = Line::from("Almacen Password Manager - Remote Sources".bold());
        let remote_section = Line::from("Current Remote".bold());
        let chunks = Layout::vertical([
                    Constraint::Min(0),
                    Constraint::Length(3),
                ]).split(area);
        let remotes: Vec<String> = self.remote_info.clone().into_iter().map(|r| format!("{} {}", r.name, r.base_url)).collect();
        frame.render_stateful_widget(List::new(remotes).block(Block::bordered().title(title.left_aligned())).highlight_style(Style::new().bold()).highlight_symbol("> "), chunks[0], &mut self.list_state);
        frame.render_widget(Paragraph::new(format!("{} {}", self.current_remote.name, self.current_remote.base_url)).block(Block::bordered().title(remote_section)), chunks[1]);
        Ok(())
    }

    fn handle_events(&mut self, event: ratatui::crossterm::event::Event) -> anyhow::Result<Option<Vec<crate::tui::Action>>> {
        let action = match event {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match self.current_screen {
                    RemoteSourceScreenMode::Query => {
                        match key_event.code {
                            KeyCode::Char('j') => {
                                self.down();
                                return Ok(None);
                            },
                            KeyCode::Char('k') => {
                                self.up();
                                return Ok(None);
                            },
                            KeyCode::Esc => {
                                return Ok(Some(vec![crate::tui::Action::GetVaults]))
                            },
                            KeyCode::Enter => {
                                return Ok(Some(vec![crate::tui::Action::SwitchRemote(self.remote_info.get(self.list_state.selected().unwrap()).unwrap().name.clone())]))
                            }
                            _ => None,
                        }
                    },
                }
            },
            _ => None,
        };
        Ok(action)
    }
}