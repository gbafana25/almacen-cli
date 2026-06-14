use ratatui::{DefaultTerminal, crossterm::event::{self}};
use serde::{Deserialize, Serialize};

use crate::{api::ApiClient, components::{Component, vault_menu::VaultMenu}, core::{DecryptedVaultItem, get_vaults}, storage::{AppConfig, Vault}};

pub struct Tui<'a> {
    config: &'a mut AppConfig,
    apiclient: &'a mut ApiClient,
    exit: bool,
    vault_menu: VaultMenu,
    current_screen: Menu,
    
}

#[derive(Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Menu {
    #[default]
    Vaults,
    Items,
}

#[derive(Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    #[default]
    GetVaults,
    GetItems,
    Exit,
}

pub enum ActionResponse {
    SyncVaults(Vec<Vault>),
    SyncItems(Vec<DecryptedVaultItem>),
}

impl<'a> Tui<'a> {
    pub fn new(config: &'a mut AppConfig, apiclient: &'a mut ApiClient) -> anyhow::Result<Self> {
        Ok( Self { config, exit: false, apiclient, current_screen: Menu::Vaults, vault_menu: VaultMenu::new() })
    }

    pub async fn run(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        self.vault_menu.register_config_handler(self.config)?;

        while !self.exit {
            self.handle_events().await?;
            terminal.draw(|frame| {
                match self.current_screen {
                    Menu::Vaults => { let _ = self.vault_menu.draw(frame, frame.area()); },
                    Menu::Items => todo!(),
                }
                
            })?;
        }
        Ok(())
    }

    async fn handle_events(&mut self) -> anyhow::Result<()> {
        let event = event::read()?;
        if let Some(action) = self.vault_menu.handle_events(event.clone())? {
            self.handle_action(action).await?;
        };
        Ok(())
    }

    async fn handle_action(&mut self, action: Action) -> anyhow::Result<()> {
        match action {
            Action::GetVaults => {
                let mut vaults: Vec<Vault> = vec![];
                match get_vaults(self.config, self.apiclient).await {
                    Ok(_vaults) => {
                        for (_index, v) in self.config.client_state.vaults.iter().enumerate() {
                            vaults.push(Vault { vault_name: v.0.to_string(), vault_id: v.1.vault_id, vault_key: vec![] });
                        }
                    },
                    Err(e) => println!("{}", e)
                }
                self.vault_menu.update(&ActionResponse::SyncVaults(vaults))?;
                
            },
            Action::GetItems => todo!(),
            Action::Exit => self.exit = true,
        }
        Ok(())
    }


}