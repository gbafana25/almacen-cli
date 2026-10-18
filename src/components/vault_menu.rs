use ratatui::{crossterm::event::{Event, KeyCode, KeyEventKind}, layout::{Constraint, Layout}, style::{Color, Style, Stylize}, symbols::border, text::Line, widgets::{Block, Clear, List, ListState, Paragraph}};

use crate::{components::Component, storage::{Vault}, tui::{Action, ActionResponse}};

#[derive(Default)]
pub struct VaultMenu {
    pub vault_info: Vec<Vault>,
    pub displayed_vaults: Vec<Vault>,
    pub list_state: ListState,
    pub screen_mode: VaultScreenMode,
    pub input_value: String,
    pub selected_input: SelectedItemInput,
    pub search_input: String,
}

#[derive(Default)]
pub enum VaultScreenMode {
    #[default]
    Query,
    Create,
    Search,
    Edit,
    Error,
}

#[derive(Default)]
pub enum SelectedItemInput {
    #[default]
    Name,
    Submit,
}

impl VaultMenu {
    pub fn new() -> Self {
        Self::default()
    }

    fn down(&mut self) {
        if self.displayed_vaults.is_empty() {
            return;
        }

        let next = match self.list_state.selected() {
            Some(i) if i + 1 < self.displayed_vaults.len() => i + 1,
            _ => 0,
        };

        self.list_state.select(Some(next));
    }

    fn up(&mut self) {
        if self.displayed_vaults.is_empty() {
            return;
        }

        let prev = match self.list_state.selected() {
            Some(0) | None => self.displayed_vaults.len() - 1,
            Some(i) => i - 1,
        };

        self.list_state.select(Some(prev));
    }
}

impl Component for VaultMenu {

    fn update(&mut self, message: &ActionResponse) -> anyhow::Result<()> {
        if let ActionResponse::SyncVaults(updated_vaults) = message {
            self.vault_info = updated_vaults.to_vec();
            self.displayed_vaults = updated_vaults.to_vec();
            if self.displayed_vaults.len() > 0 {
                self.list_state.select(Some(0));
            }
        } else if let ActionResponse::ResponseError(error_message) = message {
            self.search_input = error_message.to_string();
        }
        Ok(())
    }
    

    fn draw(&mut self, frame: &mut ratatui::prelude::Frame, area: ratatui::prelude::Rect) -> anyhow::Result<()> {
        let title = Line::from("Almacen Password Manager - Vaults".bold());
        let instructions = Line::from(vec![
            "<v>: ".into(),
            "fetch ".blue().bold(),
            "<c>: ".into(),
            "create ".blue().bold(),
            "<e> ".into(),
            "rename ".blue().bold(),
            "<l>: ".into(),
            "login ".blue().bold(),
            "<s>: ".into(),
            "remote sources ".blue().bold(),
            "<q>: ".into(),
            "quit ".blue().bold(),
        ]);
        let chunks = Layout::vertical([
                    Constraint::Min(0),
                    Constraint::Length(3),
                ]).split(area);
        let vaults: Vec<String> = self.displayed_vaults.clone().into_iter().map(|v| format!("{} {}", v.vault_name, v.vault_id)).collect();
        frame.render_stateful_widget(List::new(vaults).block(Block::bordered().title(title.left_aligned()).title_bottom(instructions.centered())).highlight_style(Style::new().bold()).highlight_symbol("> "), chunks[0], &mut self.list_state);
        if let VaultScreenMode::Search = self.screen_mode {
            frame.render_widget(Paragraph::new(self.search_input.clone().bold().yellow()).block(Block::bordered().yellow().border_set(border::THICK)), chunks[1]);
        }

        if let VaultScreenMode::Error = self.screen_mode {
            frame.render_widget(Paragraph::new(self.search_input.clone().bold().red()).block(Block::bordered().red().border_set(border::THICK)), chunks[1]);
        }
        if let VaultScreenMode::Create | VaultScreenMode::Edit = self.screen_mode {
            // render create vault popup
            let popup_block = match self.screen_mode {
                VaultScreenMode::Create => Line::from("Create Vault".white()),
                VaultScreenMode::Edit => Line::from("Edit Vault".white()),
                _ => Line::from(""),
            };
            
            let centered_area = area.centered(Constraint::Percentage(60), Constraint::Percentage(20));
            // clears out any background in the area before rendering the popup
            frame.render_widget(Clear, centered_area);

             
            let layout = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Length(1),
            ]);
            

            let [label, input_area, submit_area] = centered_area.layout(&layout);
            let input_label = Block::bordered().title("Vault Name");
            let submit_label = match self.screen_mode {
                VaultScreenMode::Create => "Create",
                VaultScreenMode::Edit => "Update",
                _ => "",
            };
            let input = Paragraph::new(self.input_value.as_str()).style({
                if let SelectedItemInput::Name = self.selected_input {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                }
            }).block(input_label);
            let submit_btn = Line::from({
                if let SelectedItemInput::Submit = self.selected_input {
                    submit_label.yellow().bold()
                } else {
                    submit_label.white().bold()
                }
            });

            frame.render_widget(popup_block, label);
            frame.render_widget(input, input_area);
            frame.render_widget(submit_btn, submit_area);

        }
        
        Ok(())
    }

    fn handle_events(&mut self, event: ratatui::crossterm::event::Event) -> anyhow::Result<Option<Vec<Action>>> {
        let action = match event {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match self.screen_mode {
                    VaultScreenMode::Query | VaultScreenMode::Error => {
                        match key_event.code {
                            KeyCode::Char('v') => {
                                self.screen_mode = VaultScreenMode::Query;
                                return Ok(Some(vec![Action::GetVaults]));
                            },
                            KeyCode::Char('q') => return Ok(Some(vec![Action::Exit])),
                            KeyCode::Char('j') => {
                                self.down();
                                return Ok(None);
                            },
                            KeyCode::Char('k') => {
                                self.up();
                                return Ok(None);
                            },
                            KeyCode::Up => {
                                self.up();
                                return Ok(None)
                            },
                            KeyCode::Down => {
                                self.down();
                                return Ok(None)
                            },
                            KeyCode::Char('c') => {
                                self.screen_mode = VaultScreenMode::Create;
                                self.selected_input = SelectedItemInput::Name;
                                self.input_value.clear();
                                return Ok(None)
                            },
                            KeyCode::Char('l') => {
                                return Ok(Some(vec![Action::Login]))
                            },
                            KeyCode::Enter => {
                                return Ok(Some(vec![Action::GetItems(self.vault_info.get(self.list_state.selected().unwrap()).unwrap().vault_id)]))
                            },
                            KeyCode::Char('s') => {
                                return Ok(Some(vec![Action::GetRemotes]))
                            }
                            KeyCode::Char('/') => {
                                self.screen_mode = VaultScreenMode::Search;
                                return Ok(None)
                            },
                            KeyCode::Char('e') => {
                                if self.displayed_vaults.len() > 0 {
                                    self.screen_mode = VaultScreenMode::Edit;
                                    self.selected_input = SelectedItemInput::Name;
                                    self.input_value = self.vault_info.get(self.list_state.selected().unwrap_or(0)).unwrap().vault_name.clone();
                                }
                                
                                return Ok(None)
                            }
                            _ => None,
                        }
                    },
                    VaultScreenMode::Create => {
                        match key_event.code {
                            KeyCode::Esc => {
                                self.screen_mode = VaultScreenMode::Query;
                                self.input_value.clear();
                                return Ok(None)
                            },
                            KeyCode::Char(anychar) => {
                                if let SelectedItemInput::Name = self.selected_input {
                                    self.input_value.push(anychar);
                                }
                                return Ok(None)
                            },
                            KeyCode::Backspace => {
                                self.input_value.pop();
                                return Ok(None)
                            },
                            KeyCode::Enter => {
                                if let SelectedItemInput::Submit = self.selected_input {
                                    if !self.input_value.is_empty() {
                                        self.screen_mode = VaultScreenMode::Query;
                                        return Ok(Some(vec![Action::CreateVault(self.input_value.clone()), Action::GetVaults]))
                                    }
                                }
                                return Ok(None)
                                
                            },
                            KeyCode::Tab => {
                                if let SelectedItemInput::Name = self.selected_input {
                                    self.selected_input = SelectedItemInput::Submit;
                                } else {
                                    self.selected_input = SelectedItemInput::Name;
                                }
                                return Ok(None)
                            },
                            _ => None,
                        }
                    },
                    VaultScreenMode::Search => {
                        match key_event.code {
                            KeyCode::Char(anychar) => {
                                self.search_input.push(anychar);
                                self.displayed_vaults.retain(|v| v.vault_name.contains(&self.search_input));
                                self.list_state.select(Some(0));
                                return Ok(None)
                            },
                            KeyCode::Backspace =>  {
                                self.search_input.pop();
                                if self.search_input.len() > 0 {
                                    self.displayed_vaults = self.vault_info.clone();
                                    self.displayed_vaults.retain(|v| v.vault_name.contains(&self.search_input));
                                } else {
                                    return Ok(Some(vec![Action::GetVaults]))
                                }
                                return Ok(None)
                            },
                            KeyCode::Esc => {
                                self.search_input.clear();
                                self.screen_mode = VaultScreenMode::Query;
                                return Ok(Some(vec![Action::GetVaults]))
                            },
                            KeyCode::Enter => {
                                return Ok(Some(vec![Action::GetItems(self.displayed_vaults.get(self.list_state.selected().unwrap()).unwrap().vault_id)]))
                            },
                            KeyCode::Up => {
                                self.up();
                                return Ok(None)
                            },
                            KeyCode::Down => {
                                self.down();
                                return Ok(None)
                            },
                            _ => None,
                        }
                    },
                    VaultScreenMode::Edit => {
                        match key_event.code {
                            KeyCode::Esc => {
                                self.screen_mode = VaultScreenMode::Query;
                                self.input_value.clear();
                                return Ok(None)
                            },
                            KeyCode::Char(anychar) => {
                                if let SelectedItemInput::Name = self.selected_input {
                                    self.input_value.push(anychar);
                                }
                                return Ok(None)
                            },
                            KeyCode::Backspace => {
                                self.input_value.pop();
                                return Ok(None)
                            },
                            KeyCode::Tab => {
                                if let SelectedItemInput::Name = self.selected_input {
                                    self.selected_input = SelectedItemInput::Submit;
                                } else {
                                    self.selected_input = SelectedItemInput::Name;
                                }
                                return Ok(None)
                            },
                            KeyCode::Enter => {
                                if let SelectedItemInput::Submit = self.selected_input {
                                    if !self.input_value.is_empty() {
                                        self.screen_mode = VaultScreenMode::Query;
                                        return Ok(Some(vec![Action::EditVault(self.input_value.clone(), self.vault_info.get(self.list_state.selected().unwrap()).unwrap().vault_name.clone()), Action::GetVaults]))
                                    }
                                }
                                return Ok(None)
                            }
                            _ => None,
                        }
                    },
                }
            },
            _ => None
        };
        Ok(action)
    }

}