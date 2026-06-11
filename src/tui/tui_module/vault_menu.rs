use ratatui::{Frame, crossterm::event::{self, Event, KeyCode, KeyEventKind}, layout::{Constraint, Layout}, style::{Style, Stylize}, text::Line, widgets::{Block, List, ListState, StatefulWidget}};

use crate::{api::api_client::ApiClient, clipboard::clipboard_handler::ClipboardHandler, storage::state_storage::{AppConfig, Vault}, tui::tui_module::{ProgramMode::{Command, Search}, SelectedMenu, TuiModule}};

#[derive(Debug, Default)]
pub struct VaultMenu {
    pub vault_info: Vec<Vault>,
    pub status_text: String,
    pub list_state: ListState,
}

impl StatefulWidget for &VaultMenu {
    type State = ListState;

    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer, state: &mut Self::State) {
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
        
        StatefulWidget::render(List::new(vaults).block(Block::bordered().title(title.left_aligned()).title_bottom(instructions.centered())).highlight_style(Style::new().bold()).highlight_symbol("> "), chunks[0], buf, state);
    }
}

impl VaultMenu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn draw(&mut self, frame: &mut Frame, tui: &mut TuiModule) {
        self.vault_info = tui.vault_info.clone();
        self.status_text = tui.status_text.clone();
        frame.render_stateful_widget(&*self, frame.area(), &mut tui.list_state.clone());
    }

    pub async fn handle_events(&mut self, app: &mut AppConfig, apiclient: &mut ApiClient, clipboard_handler: &mut ClipboardHandler, tui: &mut TuiModule) -> anyhow::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Char('v') => {
                        // get vaults
                        tui.refresh_vault_list(app, apiclient).await;
                    },
                    KeyCode::Char('q') => {
                        tui.exit = true;
                    },
                    KeyCode::Char('k') => tui.move_up(),
                    KeyCode::Char('j') => tui.move_down(),
                    KeyCode::Down => tui.move_down(),
                    KeyCode::Up => tui.move_up(),
                    KeyCode::Enter => {
                        tui.status_text.clear();
                        tui.refresh_item_list(app, apiclient).await;
                    },
                    KeyCode::Char('/') => {
                        tui.set_program_mode(Search);
                        tui.status_text.clear();
                    },
                    KeyCode::Esc => {
                        tui.set_program_mode(Command);
                        tui.set_selected_menu(SelectedMenu::Vaults);
                        tui.status_text.clear();
                    },
                    _ => {}
                }
            },
            _ => {}
        }
        Ok(())
    }
}