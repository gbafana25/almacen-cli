use anyhow::Ok;
use ratatui::{crossterm::event::{Event, KeyCode, KeyEventKind}, layout::{Constraint, Layout}, style::{Color, Style, Stylize}, symbols::border, text::Line, widgets::{Block, Clear, List, ListState, Paragraph}};
use uuid::Uuid;

use crate::{components::Component, core::DecryptedVaultItem, tui::{Action::{CopyItemContent, CopyItemName}, ActionResponse}};

#[derive(Default)]
pub struct ItemMenu {
    pub item_info: Vec<DecryptedVaultItem>,
    pub displayed_items: Vec<DecryptedVaultItem>,
    pub list_state: ListState,
    pub screen_mode: ItemScreenMode,
    pub input_item_name: String,
    pub input_item_value: String,
    pub selected_input: SelectedItemInput,
    pub vault_id: Uuid,
    pub search_input: String,
}

#[derive(Default)]
pub enum ItemScreenMode {
    #[default]
    Query,
    Create,
    Search,
    Edit,
}

#[derive(Default, Clone, PartialEq)]
pub enum SelectedItemInput {
    #[default]
    Name,
    Value,
    Submit,
}

impl SelectedItemInput {
    const INPUT_OBJECTS: &'static [SelectedItemInput] = &[
        SelectedItemInput::Name,
        SelectedItemInput::Value,
        SelectedItemInput::Submit,
    ];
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
            self.displayed_items = items.to_vec();
            self.vault_id = *vault_id;
            if self.displayed_items.len() > 0 {
                self.list_state.select(Some(0));
            }
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut ratatui::prelude::Frame, area: ratatui::prelude::Rect) -> anyhow::Result<()> {
        let title = Line::from("Almacen Password Manager - Items".bold());
        let copy_instructions = Line::from(vec![
            "<d>: ".into(),
            "copy secret name ".green().bold(),
            "<f>: ".into(),
            "copy secret value ".green().bold(),
            "<e> ".into(),
            "edit secret ".green().bold(),
            "<r>: ".into(),
            "refresh ".green().bold(),
            "<c>: ".into(),
            "create item".green().bold(),
        ]);
        let chunks = Layout::vertical([
                    Constraint::Min(0),
                    Constraint::Length(3),
                ]).split(area);

        let items: Vec<String> = self.displayed_items.clone().into_iter().map(|item| format!("{} {}", item.name, item.id)).collect();

        frame.render_stateful_widget(List::new(items).block(Block::bordered().title(title.left_aligned()).title_bottom(copy_instructions.centered())).highlight_style(Style::new().bold()).highlight_symbol("> "), chunks[0], &mut self.list_state);
        if let ItemScreenMode::Search = self.screen_mode {
            frame.render_widget(Paragraph::new(self.search_input.clone().bold().yellow()).block(Block::bordered().yellow().border_set(border::THICK)), chunks[1]);
        }
        if let ItemScreenMode::Create | ItemScreenMode::Edit = self.screen_mode {
            let popup_block = match self.screen_mode {
                ItemScreenMode::Create => Line::from("Create Item".white()),
                ItemScreenMode::Edit => Line::from("Edit Item".white()),
                _ => Line::from(""),
            };
            let centered_area = area.centered(Constraint::Percentage(60), Constraint::Percentage(40));
            // clears out any background in the area before rendering the popup
            frame.render_widget(Clear, centered_area);

            let layout = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(1),
            ]);

            let [dialog_title, name_area, value_area, submit_area] = centered_area.layout(&layout);
            let name_label = Block::bordered().title("Item Name");
            let value_label = Block::bordered().title("Item Value");
            let submit_label = match self.screen_mode {
                ItemScreenMode::Create => "Create",
                ItemScreenMode::Edit => "Update",
                _ => "",
            };

            let name_input = Paragraph::new(self.input_item_name.as_str()).style({
                if let SelectedItemInput::Name = self.selected_input {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                }
            }).block(name_label);
            let value_input = Paragraph::new(self.input_item_value.as_str()).style({
                if let SelectedItemInput::Value = self.selected_input {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                }
            }).block(value_label);
            let submit_btn = Line::from({
                if let SelectedItemInput::Submit = self.selected_input {
                    submit_label.yellow().bold()
                } else {
                    submit_label.white().bold()
                }
            });

            frame.render_widget(popup_block, dialog_title);
            frame.render_widget(name_input, name_area);
            frame.render_widget(value_input, value_area);
            frame.render_widget(submit_btn, submit_area);
        }
        Ok(())
    }

    fn handle_events(&mut self, event: ratatui::crossterm::event::Event) -> anyhow::Result<Option<Vec<crate::tui::Action>>> {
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
                                return Ok(Some(vec![crate::tui::Action::GetVaults]));
                            },
                            KeyCode::Char('d') => {
                                return Ok(Some(vec![CopyItemName(self.item_info.get(self.list_state.selected().unwrap()).unwrap().name.clone())]))
                            },
                            KeyCode::Char('f') => {
                                return Ok(Some(vec![CopyItemContent(self.item_info.get(self.list_state.selected().unwrap()).unwrap().content.clone())]))
                            },
                            KeyCode::Char('c') => {
                                self.screen_mode = ItemScreenMode::Create;
                                self.selected_input = SelectedItemInput::Name;
                                return Ok(None)
                            },
                            KeyCode::Char('r') => {
                                self.screen_mode = ItemScreenMode::Query;
                                return Ok(Some(vec![crate::tui::Action::GetItems(self.vault_id)]));
                            },
                            KeyCode::Char('/') => {
                                self.screen_mode = ItemScreenMode::Search;
                                return Ok(None)
                            },
                            KeyCode::Char('e') => {
                                if self.displayed_items.len() > 0 {
                                    self.screen_mode = ItemScreenMode::Edit;
                                    self.selected_input = SelectedItemInput::Name;
                                    self.input_item_name = self.item_info.get(self.list_state.selected().unwrap_or(0)).unwrap().name.clone();
                                    self.input_item_value = self.item_info.get(self.list_state.selected().unwrap_or(0)).unwrap().content.clone();
                                }
                                return Ok(None)
                            }
                            _ => None,
                        }
                    },
                    ItemScreenMode::Create => {
                        match key_event.code {
                            KeyCode::Tab => {
                                for (i, _) in SelectedItemInput::INPUT_OBJECTS.iter().enumerate() {
                                    if self.selected_input == SelectedItemInput::INPUT_OBJECTS[i] {
                                        if i == SelectedItemInput::INPUT_OBJECTS.len() - 1 {
                                            self.selected_input = SelectedItemInput::INPUT_OBJECTS[0].clone();
                                            return Ok(None)
                                        } else {
                                            self.selected_input = SelectedItemInput::INPUT_OBJECTS[i+1].clone();
                                            return Ok(None)
                                        }
                                        
                                    }
                                }
                                return Ok(None);
                            },
                            KeyCode::Char(anychar) => {
                                match self.selected_input {
                                    SelectedItemInput::Name => self.input_item_name.push(anychar),
                                    SelectedItemInput::Value => self.input_item_value.push(anychar),
                                    _ => return Ok(None)
                                }
                                return Ok(None)
                            },
                            KeyCode::Esc => {
                                self.screen_mode = ItemScreenMode::Query;
                                self.clear_inputs();
                                return Ok(Some(vec![crate::tui::Action::GetItems(self.vault_id)]))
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
                                    _ => return Ok(None)
                                }
                            },
                            KeyCode::Enter => {
                                if let SelectedItemInput::Submit = self.selected_input {
                                    if !self.input_item_name.is_empty() || !self.input_item_value.is_empty() {
                                        self.screen_mode = ItemScreenMode::Query;
                                        return Ok(Some(vec![crate::tui::Action::CreateItem(self.input_item_name.clone(), self.input_item_value.clone(), self.vault_id), crate::tui::Action::GetItems(self.vault_id)]));
                                    }
                                }
                                return Ok(None)
                                
                            }
                            _ => None,
                        }
                    },
                    ItemScreenMode::Search => {
                        match key_event.code {
                            KeyCode::Char(anychar) => {
                                self.search_input.push(anychar);
                                self.displayed_items.retain(|i| i.name.contains(&self.search_input));
                                self.list_state.select(Some(0));
                                return Ok(None)
                            },
                            KeyCode::Backspace => {
                                self.search_input.pop();
                                if self.search_input.len() > 0 {
                                    self.displayed_items = self.item_info.clone();
                                    self.displayed_items.retain(|i| i.name.contains(&self.search_input));
                                } else {
                                    return Ok(Some(vec![crate::tui::Action::GetItems(self.vault_id)]));
                                }
                                return Ok(None)
                            }
                            KeyCode::Esc => {
                                self.screen_mode = ItemScreenMode::Query;
                                self.search_input.clear();
                                return Ok(Some(vec![crate::tui::Action::GetItems(self.vault_id)]))
                            },
                            KeyCode::Up => {
                                self.up();
                                return Ok(None)
                            },
                            KeyCode::Down => {
                                self.down();
                                return Ok(None)
                            },
                            KeyCode::Enter => {
                                if self.displayed_items.len() != 0 { return Ok(Some(vec![CopyItemContent(self.displayed_items.get(self.list_state.selected().unwrap()).unwrap().content.clone())])) }
                                return Ok(None)
                            }
                            _ => None,
                        }
                    },
                    ItemScreenMode::Edit => {
                        match key_event.code {
                            KeyCode::Tab => {
                                for (i, _) in SelectedItemInput::INPUT_OBJECTS.iter().enumerate() {
                                    if self.selected_input == SelectedItemInput::INPUT_OBJECTS[i] {
                                        if i == SelectedItemInput::INPUT_OBJECTS.len() - 1 {
                                            self.selected_input = SelectedItemInput::INPUT_OBJECTS[0].clone();
                                            return Ok(None)
                                        } else {
                                            self.selected_input = SelectedItemInput::INPUT_OBJECTS[i+1].clone();
                                            return Ok(None)
                                        }
                                        
                                    }
                                }
                                return Ok(None);
                            },
                            KeyCode::Char(anychar) => {
                                match self.selected_input {
                                    SelectedItemInput::Name => self.input_item_name.push(anychar),
                                    SelectedItemInput::Value => self.input_item_value.push(anychar),
                                    _ => return Ok(None)
                                }
                                return Ok(None)
                            },
                            KeyCode::Esc => {
                                self.screen_mode = ItemScreenMode::Query;
                                self.clear_inputs();
                                return Ok(Some(vec![crate::tui::Action::GetItems(self.vault_id)]))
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
                                    _ => return Ok(None)
                                }
                            },
                            KeyCode::Enter => {
                                if let SelectedItemInput::Submit = self.selected_input {
                                    if !self.input_item_name.is_empty() || !self.input_item_value.is_empty() {
                                        self.screen_mode = ItemScreenMode::Query;
                                        return Ok(Some(vec![crate::tui::Action::EditItem(self.item_info.get(self.list_state.selected().unwrap()).unwrap().name.clone(), self.input_item_name.clone(), self.input_item_value.clone()), crate::tui::Action::GetItems(self.vault_id)]))
                                    }
                                }
                                return Ok(None)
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