use ratatui::layout::{Constraint, Layout};
use ratatui::style::Style;
use ratatui::{
    DefaultTerminal, Frame, crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::Stylize, symbols::border, text::{Line, Text}, widgets::{Block, List, ListState, Paragraph, StatefulWidget, Widget}
};
use crate::core::core_utilities::{DecryptedVaultItem, get_vault, get_vault_items};
use crate::{api::api_client::ApiClient, core::core_utilities::{get_devices, get_vaults, login}, storage::state_storage::{AppConfig, Vault}, tui::tui_module::ProgramMode::{Command, Search}};

#[derive(Debug, Default)]
pub struct TuiModule {
    pub exit: bool,
    pub status_text: String,
    pub vault_info: Vec<Vault>,
    pub item_info: Vec<DecryptedVaultItem>,
    pub list_state: ListState,
    pub program_mode: ProgramMode,
}

#[derive(Debug, Default)]
pub enum ProgramMode {
    #[default]
    Command,
    Search,
}

impl StatefulWidget for &TuiModule {
    type State = ListState;

    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer, state: &mut Self::State) {
        let title = Line::from("Almacen Password Manager".bold());
        let instructions = Line::from(vec![
            "<s>: ".into(),
            "login ".blue().bold(),
            "<v>: ".into(),
            " get vaults".blue().bold(),
        ]);

        let search_mode_instructions = Line::from(vec![
            "(Search Mode)".bold(),
        ]);

        let block = match self.program_mode {
            Command => Block::bordered().title(title.centered()).title_bottom(instructions.centered()).green().border_set(border::THICK),
            Search =>  Block::bordered().title(title.centered()).title_bottom(search_mode_instructions.centered()).yellow().border_set(border::THICK)
        };

        let welcome_text = Text::from(vec![Line::from(vec![
            self.status_text.clone().into(),
        ])]);

        let vaults: Vec<String> = self.vault_info.clone().into_iter().map(|v| format!("{} {}", v.vault_name, v.vault_id)).collect();
        let items: Vec<String> = self.item_info.clone().into_iter().map(|i| format!("{} {}", i.name, i.id)).collect();

        let chunks = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Min(0),
        ]).split(area);

        Paragraph::new(welcome_text)
            .block(block)
            .render(chunks[0], buf);


        StatefulWidget::render(
            List::new(vaults)
                .block(Block::bordered())
                .highlight_style(Style::new().bold())
                .highlight_symbol(">> "),
            chunks[1],
            buf,
            state,
        );

        StatefulWidget::render(
            List::new(items).block(Block::bordered()).highlight_style(Style::new().bold()).highlight_symbol(">> "), chunks[2], buf, state);

    }
}

impl TuiModule {

    pub async fn run(&mut self, terminal: &mut DefaultTerminal, app: &mut AppConfig, apiclient: &mut ApiClient) -> anyhow::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events(app, apiclient).await?;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        frame.render_stateful_widget(&*self, frame.area(), &mut self.list_state.clone());
    }

    async fn handle_events(&mut self, app: &mut AppConfig, apiclient: &mut ApiClient) -> anyhow::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match self.program_mode {
                    Command => self.handle_command_events(key_event, app, apiclient).await,
                    Search => self.handle_search_events(key_event, app, apiclient).await,
                }
                
            },
            _ => {}
        }
        Ok(())
    }

    async fn handle_search_events(&mut self, key_event: KeyEvent, app: &mut AppConfig, apiclient: &mut ApiClient) {
        match key_event.code {
            KeyCode::Char(anychar) => {
                self.append_status_text(anychar);
                self.refresh_vault_list(app, apiclient).await;
                
                self.vault_info.retain(|v| v.vault_name.contains(&self.status_text));
            },
            KeyCode::Backspace => {
                self.backspace_status_text();
                self.refresh_vault_list(app, apiclient).await;
                
                self.vault_info.retain(|v| v.vault_name.contains(&self.status_text));
            },
            KeyCode::Esc => {
                self.set_program_mode(Command);
                self.status_text.clear();
            },
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            KeyCode::Enter => {
                // get selected vaults items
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
                                    },
                                    Err(e) => println!("{}", e)
                                }
                            },
                            Err(_e) => println!("Unable to retrieve vault1"),
                        }
                    },
                    None => println!("Unable to retrieve vault from local storage"),
                }
                
            }
            _ => {}
        }
    }

    async fn handle_command_events(&mut self, key_event: KeyEvent, app: &mut AppConfig, apiclient: &mut ApiClient) {
        let _ = apiclient;
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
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
                    },
                    Err(e) => println!("{}", e)
                }
                self.vault_info.append(&mut vaults);
            },
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            KeyCode::Char('k') => self.move_up(),
            KeyCode::Char('j') => self.move_down(),
            KeyCode::Char('/') => {
                self.set_program_mode(Search);
                self.status_text.clear();
            },
            KeyCode::Esc => self.set_program_mode(Command),
            KeyCode::Enter => {
                // get selected vaults items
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
                    self.list_state.select(Some(self.vault_info.len() - 1));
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
                if i >= self.vault_info.len() - 1 { 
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

    fn append_status_text(&mut self, input_char: char) {
        self.status_text.push(input_char)
    }

    fn backspace_status_text(&mut self) {
        self.status_text.pop();
    }

    async fn refresh_vault_list(&mut self, app: &mut AppConfig, apiclient: &mut ApiClient) {
        let mut vaults: Vec<Vault> = vec![];
        self.vault_info.clear();
        match get_vaults(app, apiclient).await {
            Ok(_vaults) => {
                self.vault_info.clear();
                for v in &app.client_state.vaults {
                    vaults.push(Vault { vault_name: v.0.to_string(), vault_id: v.1.vault_id, vault_key: vec![] })
                }
            },
            Err(e) => println!("{}", e)
        }
        self.vault_info.append(&mut vaults);
    }
}