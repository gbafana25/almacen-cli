use ratatui::layout::{Constraint, Layout};
use ratatui::style::Style;
use ratatui::{
    DefaultTerminal, Frame, crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::Stylize, symbols::border, text::{Line, Text}, widgets::{Block, List, ListState, Paragraph, StatefulWidget, Widget}
};
use uuid::Uuid;
use crate::clipboard::clipboard_handler::ClipboardHandler;
use crate::core::core_utilities::{DecryptedVaultItem, create_vault, create_vault_item, get_vault, get_vault_items};
use crate::tui::tui_module::ProgramMode::{CreateItem, CreateVault};
use crate::{api::api_client::ApiClient, core::core_utilities::{get_devices, get_vaults, login}, storage::state_storage::{AppConfig, Vault}, tui::tui_module::ProgramMode::{Command, Search}};

#[derive(Debug, Default)]
pub struct TuiModule {
    pub exit: bool,
    pub status_text: String,
    pub item_name: String,
    pub item_value: String, // receives masked input
    pub item_secret: String, // stores actual string
    pub vault_info: Vec<Vault>,
    pub item_info: Vec<DecryptedVaultItem>,
    pub list_state: ListState,
    pub program_mode: ProgramMode,
    pub selected_menu: SelectedMenu,
    pub selected_item_input: SelectedItemInput,
}

#[derive(Debug, Default)]
pub enum ProgramMode {
    #[default]
    Command,
    Search,
    CreateVault,
    CreateItem,
}

#[derive(Debug, Default)]
pub enum SelectedMenu {
    #[default]
    Vaults,
    Items,
}

#[derive(Debug, Default)]
pub enum SelectedItemInput {
    #[default]
    ItemName,
    ItemValue,
}

impl StatefulWidget for &TuiModule {
    type State = ListState;

    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer, state: &mut Self::State) {
        let title = Line::from("Almacen Password Manager".bold());
        let item_name_label = Line::from("Item Name".bold());
        let item_value_label = Line::from("Item Value".bold());
        let instructions = Line::from(vec![
            "<s>: ".into(),
            "login ".blue().bold(),
            "<v>: ".into(),
            "get vaults ".blue().bold(),
            "<c>: ".into(),
            "create vault ".blue().bold(),
            "<n>: ".into(),
            "new item".blue().bold(),
        ]);

        let search_mode_instructions = Line::from(vec![
            "(Search Mode)".bold(),
        ]);

        let create_vault_mode_instructions = Line::from(vec![
            "(Enter Vault Name)".bold(),
        ]);

        let copy_instructions = Line::from(vec![
            "<d>: ".into(),
            "copy secret name ".green().bold(),
            "<f>: ".into(),
            "copy secret value ".green().bold(),
        ]);

        let block = match self.selected_menu {
            SelectedMenu::Items => Block::bordered().title(title.centered()).title_bottom(copy_instructions.centered()).border_set(border::THICK),
            _ => {
                match self.program_mode {
                    Command => Block::bordered().title(title.centered()).title_bottom(instructions.centered()).green().border_set(border::THICK),
                    Search =>  Block::bordered().title(title.centered()).title_bottom(search_mode_instructions.centered()).yellow().border_set(border::THICK),
                    CreateVault => Block::bordered().title(title.centered()).title_bottom(create_vault_mode_instructions.centered()).border_set(border::THICK),
                    CreateItem => Block::bordered()
                }
            }  
        }; 

        let top_bar_text = if let ProgramMode::CreateItem = self.program_mode {
            Text::from(vec![
                Line::from(vec![self.item_name.clone().into()]),
            ])
            } else {
                Text::from(vec![Line::from(vec![self.status_text.clone().into()])])
            };

        let vaults: Vec<String> = self.vault_info.clone().into_iter().map(|v| format!("{} {}", v.vault_name, v.vault_id)).collect();
        let items: Vec<String> = self.item_info.clone().into_iter().map(|i| format!("{} {}", i.name, i.id)).collect();

        let chunks = if let ProgramMode::CreateItem = self.program_mode {
            Layout::vertical([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(0),
            ]).split(area)
            } else {
                Layout::vertical([
                    Constraint::Length(3),
                    Constraint::Min(0),
                ]).split(area)
        };

        match self.selected_item_input {
            SelectedItemInput::ItemName => {
                if let ProgramMode::CreateItem = self.program_mode {
                    Paragraph::new(top_bar_text.bold()).block(block.clone().title(item_name_label).cyan().border_set(border::THICK)).render(chunks[0], buf);
                } else {
                    Paragraph::new(top_bar_text.bold()).block(block.clone()).render(chunks[0], buf);
                }
                
            },
            SelectedItemInput::ItemValue => Paragraph::new(top_bar_text).block(block.clone()).render(chunks[0], buf),
        }

            if let ProgramMode::CreateItem = self.program_mode {
                match self.selected_item_input {
                    SelectedItemInput::ItemName => {
                        let secondary_bar = Text::from(vec![Line::from(vec![self.item_value.clone().into()])]);
                        Paragraph::new(secondary_bar)
                            .block(block)
                            .render(chunks[1], buf);
                    
                    },
                    SelectedItemInput::ItemValue => {
                        let secondary_bar = Text::from(vec![Line::from(vec![self.item_value.clone().bold()])]);
                        Paragraph::new(secondary_bar)
                            .block(block.title(item_value_label).cyan().border_set(border::THICK))
                            .render(chunks[1], buf);
                    
                    },
                };
                
                StatefulWidget::render(
                    List::new(vaults)
                        .block(Block::bordered())
                        .highlight_style(Style::new().bold())
                        .highlight_symbol(">> "),
                    chunks[2],
                    buf,
                    state,
                );
            } else {
                match self.selected_menu {
                    SelectedMenu::Vaults => {
                        StatefulWidget::render(
                            List::new(vaults)
                                .block(Block::bordered())
                                .highlight_style(Style::new().bold())
                                .highlight_symbol(">> "),
                            chunks[1],
                            buf,
                            state,
                        );
                    },
                    SelectedMenu::Items => {
                        StatefulWidget::render(
                    List::new(items).block(Block::bordered()).highlight_style(Style::new().bold()).highlight_symbol(">> "), chunks[1], buf, state);
                    },
                }
            }
        

    }
}

impl TuiModule {

    pub async fn run(&mut self, terminal: &mut DefaultTerminal, app: &mut AppConfig, apiclient: &mut ApiClient, clipboard_handler: &mut ClipboardHandler) -> anyhow::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events(app, apiclient, clipboard_handler).await?;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        frame.render_stateful_widget(&*self, frame.area(), &mut self.list_state.clone());
    }

    async fn handle_events(&mut self, app: &mut AppConfig, apiclient: &mut ApiClient, clipboard_handler: &mut ClipboardHandler) -> anyhow::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match self.program_mode {
                    Command => self.handle_command_events(key_event, app, apiclient, clipboard_handler).await,
                    Search => self.handle_search_events(key_event, app, apiclient, clipboard_handler).await,
                    CreateVault => self.handle_create_vault_events(key_event, app, apiclient).await,
                    CreateItem => self.handle_create_item_events(key_event, app, apiclient).await,
                }
                
            },
            _ => {}
        }
        Ok(())
    }

    async fn handle_create_item_events(&mut self, key_event: KeyEvent, app: &mut AppConfig, apiclient: &mut ApiClient) {
        match key_event.code {
            KeyCode::Char(anychar) => {
                self.append_item_input(anychar);
            },
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            KeyCode::Backspace => self.backspace_item_input(),
            KeyCode::Tab => self.toggle_selected_input(),
            KeyCode::Esc => self.set_program_mode(Command),
            KeyCode::Enter => {
                let _ = get_vaults(app, apiclient).await;
                let selected_vault_index = match self.list_state.selected() { Some(i) => i, None => 0, };
                let vault_id = match self.vault_info.get(selected_vault_index) {
                    Some(v) => v.vault_id,
                    None => Uuid::new_v4(),
                };

                create_vault_item(app, &vault_id, &self.item_name, &self.item_secret, apiclient).await.unwrap();
                self.set_program_mode(Command);
            },
            _ => {}
        }
    }

    async fn handle_create_vault_events(&mut self, key_event: KeyEvent, app: &mut AppConfig, apiclient: &mut ApiClient) {
        match key_event.code {
            KeyCode::Char(anychar) => {
                self.append_status_text(anychar);
            },
            KeyCode::Backspace => self.backspace_status_text(),
            KeyCode::Enter => {
                let _ = create_vault(app, &self.status_text, apiclient).await;
                self.set_program_mode(Command);
                self.status_text.clear();
            },
            KeyCode::Esc => self.set_program_mode(Command),
            _ => {}
        }
    }

    async fn handle_search_events(&mut self, key_event: KeyEvent, app: &mut AppConfig, apiclient: &mut ApiClient, clipboard_handler: &mut ClipboardHandler) {
        match key_event.code {
            KeyCode::Char(anychar) => {
                self.append_status_text(anychar);
                match self.selected_menu {
                    SelectedMenu::Vaults => {
                        self.refresh_vault_list(app, apiclient).await;
                        self.vault_info.retain(|v| v.vault_name.contains(&self.status_text));
                        //self.list_state.select(Some(0));
                    },
                    SelectedMenu::Items => {
                        if self.item_info.len() == 0 || self.status_text.len() == 0 { self.refresh_item_list(app, apiclient).await; }
                        self.item_info.retain(|i| i.name.contains(&self.status_text));
                    },
                }
            },
            KeyCode::Backspace => {
                self.backspace_status_text();
                match self.selected_menu {
                    SelectedMenu::Vaults => {
                        self.refresh_vault_list(app, apiclient).await;
                        if self.status_text.len() > 0 { self.vault_info.retain(|v| v.vault_name.contains(&self.status_text)); }
                    },
                    SelectedMenu::Items => {
                        if self.item_info.len() == 0 || self.status_text.len() == 0 { self.refresh_item_list(app, apiclient).await; }
                        if self.status_text.len() > 0 { self.item_info.retain(|i| i.name.contains(&self.status_text)); }
                    }
                }
                
            },
            KeyCode::Esc => {
                self.set_program_mode(Command);
                self.status_text.clear();
            },
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            KeyCode::Enter => {
                // get vault items or copy item
                match self.selected_menu {
                    SelectedMenu::Vaults => {
                        self.status_text.clear();
                        self.item_info.clear();
                        let selected_vault_index = match self.list_state.selected() { Some(i) => i, None => 0, };
                        let vault_name = match self.vault_info.get(selected_vault_index) {
                            Some(v) => v.vault_name.clone(),
                            None => String::from("Error getting vault"),
                        };
                        let _ = app.get_vault(&vault_name);
                        match app.client_state.vaults.get(&vault_name) {
                            Some(vault) => {
                                let vault_id = vault.vault_id;
                                match get_vault(app, &vault_id, apiclient).await {
                                    Ok(_) => {
                                        match get_vault_items(app, &vault_id, apiclient).await {
                                            Ok(items) => {
                                                for i in items {
                                                    self.item_info.push(i);
                                                    //println!("Item: {} ({}), Content: {}", i.name, i.id, i.content);

                                                }
                                                self.set_selected_menu(SelectedMenu::Items);
                                            },
                                            Err(e) => println!("{}", e)
                                        }
                                    },
                                    Err(_e) => println!("Unable to retrieve vault1"),
                                }
                            },
                            None => println!("Unable to retrieve vault from local storage"),
                        }
                    },
                    SelectedMenu::Items => {
                        println!("{:?}", self.item_info);
                        let _ = match self.item_info.get(self.list_state.selected().unwrap()) {
                            Some(i) => clipboard_handler.copy_to_clipboard(&i.content.clone()),
                            None => {
                                self.status_text = "Failed to copy to clipboard".to_string();
                                Ok(())
                            },
                        };
                    },
                }
                
                
            }
            _ => {}
        }
    }

    async fn handle_command_events(&mut self, key_event: KeyEvent, app: &mut AppConfig, apiclient: &mut ApiClient, clipboard_handler: &mut ClipboardHandler) {
        let _ = apiclient;
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('d') => {
                if let SelectedMenu::Items = self.selected_menu {
                    let selected_item = match self.list_state.selected() {
                            Some(idx) => idx,
                            None => 0,
                        };
                        let _ = match self.item_info.get(selected_item) {
                            Some(i) => clipboard_handler.copy_to_clipboard(&i.name).unwrap(),
                            None => println!("{:?}, {}", self.item_info, selected_item),
                        };
                }
            },
            KeyCode::Char('f') => {
                let selected_item = match self.list_state.selected() {
                    Some(idx) => idx,
                    None => 0,
                };
                let _ = match self.item_info.get(selected_item) {
                    Some(i) => clipboard_handler.copy_to_clipboard(&i.content).unwrap(),
                    None => println!("{:?}, {}", self.item_info, selected_item),
                };
            }
            KeyCode::Char('s') => {
                app.get_password().unwrap();
                let password = app.client_state.auth_state.password.to_string();
                match login(app, &password, apiclient).await {
                    Ok(_) => {
                        let _ = get_devices(app, apiclient).await;
                    },
                    Err(e) => println!("{}", e),
                }
                self.status_text("Logged in".to_string());
                
            },
            KeyCode::Char('v') => {
                let mut vaults: Vec<Vault> = vec![];
                self.vault_info.clear();
                match get_vaults(app, apiclient).await {
                    Ok(_vaults) => {
                        for v in &app.client_state.vaults {
                            vaults.push(Vault { vault_name: v.0.to_string(), vault_id: v.1.vault_id, vault_key: vec![] })
                        }
                        self.set_selected_menu(SelectedMenu::Vaults);
                        self.list_state.select(Some(0));
                    },
                    Err(e) => println!("{}", e)
                }
                self.vault_info.append(&mut vaults);
            },
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            KeyCode::Char('k') => self.move_up(),
            KeyCode::Char('j') => self.move_down(),
            KeyCode::Char('n') => { 
                self.set_program_mode(CreateItem);
                self.item_name.clear();
                self.item_value.clear();
                self.item_secret.clear();
                let mut vaults: Vec<Vault> = vec![];
                self.vault_info.clear();
                match get_vaults(app, apiclient).await {
                    Ok(_vaults) => {
                        for v in &app.client_state.vaults {
                            vaults.push(Vault { vault_name: v.0.to_string(), vault_id: v.1.vault_id, vault_key: vec![] })
                        }
                        self.set_selected_menu(SelectedMenu::Vaults)
                    },
                    Err(e) => println!("{}", e)
                }
                self.vault_info.append(&mut vaults); 
            },
            KeyCode::Char('c') => {
                self.set_program_mode(CreateVault);
                self.status_text.clear();
            },
            KeyCode::Char('/') => {
                self.set_program_mode(Search);
                self.status_text.clear();
            },
            KeyCode::Esc => {
                self.set_program_mode(Command);
                self.set_selected_menu(SelectedMenu::Vaults);
                self.status_text.clear();
            },
            KeyCode::Enter => {
                // get vault items or copy item
                match self.selected_menu {
                    SelectedMenu::Vaults => {
                        self.status_text.clear();
                        self.item_info.clear();
                        let selected_vault_index = match self.list_state.selected() { Some(i) => i, None => 0, };
                        let vault_name = match self.vault_info.get(selected_vault_index) {
                            Some(v) => v.vault_name.clone(),
                            None => String::from("Error getting vault"),
                        };
                        let _ = app.get_vault(&vault_name);
                        match app.client_state.vaults.get(&vault_name) {
                            Some(vault) => {
                                let vault_id = vault.vault_id;
                                match get_vault(app, &vault_id, apiclient).await {
                                    Ok(_) => {
                                        match get_vault_items(app, &vault_id, apiclient).await {
                                            Ok(items) => {
                                                for i in items {
                                                    self.item_info.push(i);
                                                    //println!("Item: {} ({}), Content: {}", i.name, i.id, i.content);

                                                }
                                                self.set_selected_menu(SelectedMenu::Items);
                                                self.list_state.select(Some(0));
                                            },
                                            Err(e) => println!("{}", e)
                                        }
                                    },
                                    Err(_e) => println!("Unable to retrieve vault1"),
                                }
                            },
                            None => println!("Unable to retrieve vault from local storage"),
                        }
                    },
                    SelectedMenu::Items => {
                        let selected_item = match self.list_state.selected() {
                            Some(idx) => idx,
                            None => 0,
                        };
                        let _ = match self.item_info.get(selected_item) {
                            Some(i) => clipboard_handler.copy_to_clipboard(&i.content.clone()).unwrap(),
                            None => println!("{:?}, {}", self.item_info, selected_item),
                        };
                        
                    },
                }
                
            },
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn status_text(&mut self, text: String) {
        self.status_text = text;
    }

    fn move_up(&mut self) {
        match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    match self.selected_menu {
                        SelectedMenu::Vaults => self.list_state.select(Some(self.vault_info.len() - 1)),
                        SelectedMenu::Items => self.list_state.select(Some(self.item_info.len() - 1)),
                    }
                } else {
                    self.list_state.select(Some(i-1));
                }
            }
            None => self.list_state.select(Some(0)),
        }
    }

    fn move_down(&mut self) {
        match self.list_state.selected() {
            Some(i) => {
                let vec_length = match self.selected_menu {
                    SelectedMenu::Vaults => self.vault_info.len(),
                    SelectedMenu::Items => self.item_info.len(),
                };
                if i >= vec_length - 1 { 
                    self.list_state.select(Some(0));
                } else {
                    self.list_state.select(Some(i+1))
                }
            },
            None => self.list_state.select(Some(0)),
        }
    }

    fn set_program_mode(&mut self, mode: ProgramMode) {
        self.program_mode = mode;
    }

    fn set_selected_menu(&mut self, mode: SelectedMenu) {
        self.selected_menu = mode;
    }

    fn append_status_text(&mut self, input_char: char) {
        self.status_text.push(input_char)
    }

    fn backspace_status_text(&mut self) {
        self.status_text.pop();
    }

    fn append_item_input(&mut self, ch: char) {
        match self.selected_item_input {
            SelectedItemInput::ItemName => self.item_name.push(ch),
            SelectedItemInput::ItemValue => {
                self.item_value.push('*');
                self.item_secret.push(ch);
            },
        }
    }

    fn backspace_item_input(&mut self) {
        match self.selected_item_input {
            SelectedItemInput::ItemName => {
                self.item_name.pop();
            },
            SelectedItemInput::ItemValue => {
                self.item_value.pop();
                self.item_secret.pop();
            },
        }
    }

    fn toggle_selected_input(&mut self) {
        match self.selected_item_input {
            SelectedItemInput::ItemName => self.selected_item_input = SelectedItemInput::ItemValue,
            SelectedItemInput::ItemValue => self.selected_item_input = SelectedItemInput::ItemName,
        }
    }

    async fn refresh_vault_list(&mut self, app: &mut AppConfig, apiclient: &mut ApiClient) {
        let mut vaults: Vec<Vault> = vec![];
        let stored_selected = self.vault_info.get(self.list_state.selected().unwrap()).unwrap();
        match get_vaults(app, apiclient).await {
            Ok(_vaults) => {
                for (index, v) in app.client_state.vaults.iter().enumerate() {
                    vaults.push(Vault { vault_name: v.0.to_string(), vault_id: v.1.vault_id, vault_key: vec![] });
                    if v.1.vault_id == stored_selected.vault_id {
                        self.list_state.select(Some(index));
                    }
                }
            },
            Err(e) => println!("{}", e)
        }
        self.vault_info.clear();
        self.vault_info.append(&mut vaults);
    }

    async fn refresh_item_list(&mut self, app: &mut AppConfig, apiclient: &mut ApiClient) {
        let mut items: Vec<DecryptedVaultItem> = vec![];
        self.item_info.clear();
        let selected_vault_index = self.list_state.selected().unwrap();
        let vault_id = match self.vault_info.get(selected_vault_index) {
            Some(v) => v.vault_id.clone(),
            None => Uuid::new_v4(),
        };
        match get_vault_items(app, &vault_id, apiclient).await {
            Ok(_items) => {
                self.item_info.clear();
                for v in _items {
                    items.push(DecryptedVaultItem { id: v.id, name: v.name, content: v.content });
                }
            },
            Err(e) => println!("{}", e)
        }
        self.item_info.append(&mut items);
    }
}
