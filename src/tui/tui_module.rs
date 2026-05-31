use ratatui::{
    DefaultTerminal, Frame, crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, style::{Style, Stylize}, symbols::border, text::{Line, Text}, widgets::{Block, List, ListDirection, Padding, Paragraph, Widget}
};
use crate::{api::api_client::ApiClient, core::core_utilities::{get_devices, get_vaults, login}, storage::state_storage::{AppConfig, Vault}};

#[derive(Debug, Default)]
pub struct TuiModule {
    pub exit: bool,
    pub status_text: String,
    pub vault_info: Vec<Vault>,
}

impl Widget for &TuiModule {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let title = Line::from("Almacen Password Manager".bold());
        let instructions = Line::from(vec![
            "<l>: ".into(),
            "login ".blue().bold(),
            "<s>: ".into(),
            "signup".blue().bold(),
            "<v>: ".into(),
            " get vaults".blue().bold(),
        ]);

        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);


        let welcome_text = Text::from(vec![Line::from(vec![
            "Start".into(),
            " text ".into(),
            self.status_text.clone().into(),
        ])]);

        let items: Vec<String> = self.vault_info.clone().into_iter().map(|v| format!("{} {}", v.vault_name, v.vault_id)).collect();

        List::new(items)
            .block(Block::bordered().padding(Padding::top(2)))
            .style(Style::new().white())
            .direction(ListDirection::TopToBottom)
            .render(area, buf);

        Paragraph::new(welcome_text)
            .centered()
            .block(block)
            .render(area, buf);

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

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    async fn handle_events(&mut self, app: &mut AppConfig, apiclient: &mut ApiClient) -> anyhow::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event, app, apiclient).await
            },
            _ => {}
        }
        Ok(())
    }

    async fn handle_key_event(&mut self, key_event: KeyEvent, app: &mut AppConfig, apiclient: &mut ApiClient) {
        let _ = apiclient;
        let _ = app;
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('l') => {
                let pass = "pass".to_string();
                match login(app, &pass, apiclient).await {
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
                            //println!("Vault: {} ({})", v.1.vault_name, v.1.vault_id);
                            vaults.push(Vault { vault_name: v.0.to_string(), vault_id: v.1.vault_id, vault_key: vec![] })
                        }
                    },
                    Err(e) => println!("{}", e)
                }
                self.vault_info.append(&mut vaults);
            }
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn status_text(&mut self, text: String) {
        self.status_text = text;
    }
}