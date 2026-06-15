use ratatui::{crossterm::event::{Event, KeyCode, KeyEventKind}, layout::{Constraint, Layout}, style::{Color, Style, Stylize}, text::Line, widgets::{Block, Clear, List, ListState, Paragraph}};
use uuid::Uuid;

use crate::{components::Component, core::DecryptedVaultItem, tui::{Action::{CopyItemContent, CopyItemName}, ActionResponse}};

#[derive(Default)]
pub struct ItemMenu {
    pub item_info: Vec<DecryptedVaultItem>,
    pub list_state: ListState,
    pub screen_mode: ItemScreenMode,
    pub input_item_name: String,
    pub input_item_value: String,
    pub selected_input: SelectedItemInput,
    pub vault_id: Uuid,
}

#[derive(Default)]
pub enum ItemScreenMode {
    #[default]
    Query,
    Create,
}

#[derive(Default)]
pub enum SelectedItemInput {
    #[default]
    Name,
    Value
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

    fn clear_inputs(&mut self) {
        self.input_item_name.clear();
        self.input_item_value.clear();
    }
}

impl Component for ItemMenu {
    fn update(&mut self, message: &crate::tui::ActionResponse) -> anyhow::Result<()> {
        if let ActionResponse::SyncItems(items, vault_id) = message {
            self.clear_inputs();
            self.screen_mode = ItemScreenMode::Query;
            self.item_info = items.to_vec();
            self.vault_id = *vault_id;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut ratatui::prelude::Frame, area: ratatui::prelude::Rect) -> anyhow::Result<()> {
        let title = Line::from("Almacen Password Manager".bold());
        let copy_instructions = Line::from(vec![
            "<d>: ".into(),
            "copy secret name ".green().bold(),
            "<f>: ".into(),
            "copy secret value ".green().bold(),
            "<r>: ".into(),
            "refresh ".green().bold(),
            "<c>: ".into(),
            "create item".green().bold(),
        ]);
        let chunks = Layout::vertical([
                    Constraint::Min(0),
                    Constraint::Length(2),
                ]).split(area);

        let items: Vec<String> = self.item_info.clone().into_iter().map(|item| format!("{} {}", item.name, item.id)).collect();

        frame.render_stateful_widget(List::new(items).block(Block::bordered().title(title.left_aligned()).title_bottom(copy_instructions.centered())).highlight_style(Style::new().bold()).highlight_symbol("> "), chunks[0], &mut self.list_state);
        
        if let ItemScreenMode::Create = self.screen_mode {
            let popup_block = Line::from("Create Item".white());
            let centered_area = area.centered(Constraint::Percentage(60), Constraint::Percentage(20));
            // clears out any background in the area before rendering the popup
            frame.render_widget(Clear, centered_area);

            let layout = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Length(3),
            ]);

            let [dialog_title, name_area, value_area] = centered_area.layout(&layout);
            let name_label = Block::bordered().title("Item Name");
            let value_label = Block::bordered().title("Item Value");
            
            let name_input = Paragraph::new(self.input_item_name.as_str()).style({
                match self.selected_input {
                    SelectedItemInput::Name => Style::default().fg(Color::Yellow),
                    SelectedItemInput::Value => Style::default()
                }
            }).block(name_label);
            let value_input = Paragraph::new(self.input_item_value.as_str()).style({
                match self.selected_input {
                    SelectedItemInput::Name => Style::default(),
                    SelectedItemInput::Value => Style::default().fg(Color::Yellow),
                }
            }).block(value_label);
            frame.render_widget(popup_block, dialog_title);
            frame.render_widget(name_input, name_area);
            frame.render_widget(value_input, value_area);
        }
        Ok(())
    }

    fn handle_events(&mut self, event: ratatui::crossterm::event::Event) -> anyhow::Result<Option<crate::tui::Action>> {
        let action = match event {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match self.screen_mode {
                    ItemScreenMode::Query => {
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
                                return Ok(Some(crate::tui::Action::GetVaults));
                            },
                            KeyCode::Char('d') => {
                                return Ok(Some(CopyItemName(self.item_info.get(self.list_state.selected().unwrap()).unwrap().name.clone())))
                            },
                            KeyCode::Char('f') => {
                                return Ok(Some(CopyItemContent(self.item_info.get(self.list_state.selected().unwrap()).unwrap().content.clone())))
                            },
                            KeyCode::Char('c') => {
                                self.screen_mode = ItemScreenMode::Create;
                                return Ok(None)
                            },
                            KeyCode::Char('r') => {
                                self.screen_mode = ItemScreenMode::Query;
                                return Ok(Some(crate::tui::Action::GetItems(self.vault_id)));
                            }
                            _ => None,
                        }
                    },
                    ItemScreenMode::Create => {
                        match key_event.code {
                            KeyCode::Tab => {
                                if let SelectedItemInput::Name = self.selected_input {
                                    self.selected_input = SelectedItemInput::Value;
                                } else {
                                    self.selected_input = SelectedItemInput::Name;
                                }
                                return Ok(None)
                            },
                            KeyCode::Char(anychar) => {
                                match self.selected_input {
                                    SelectedItemInput::Name => self.input_item_name.push(anychar),
                                    SelectedItemInput::Value => self.input_item_value.push(anychar),
                                }
                                return Ok(None)
                            },
                            KeyCode::Esc => {
                                self.screen_mode = ItemScreenMode::Query;
                                self.clear_inputs();
                                return Ok(Some(crate::tui::Action::GetItems(self.vault_id)))
                            },
                            KeyCode::Backspace => {
                                match self.selected_input {
                                    SelectedItemInput::Name => {
                                        self.input_item_name.pop();
                                        return Ok(None)
                                    },
                                    SelectedItemInput::Value => {
                                        self.input_item_value.pop();
                                        return Ok(None)
                                    },
                                }
                            },
                            KeyCode::Enter => {
                                self.screen_mode = ItemScreenMode::Query;
                                return Ok(Some(crate::tui::Action::CreateItem(self.input_item_name.clone(), self.input_item_value.clone(), self.vault_id)))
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