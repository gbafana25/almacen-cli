use ratatui::{DefaultTerminal, crossterm::event::{self}};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{api::ApiClient, clipboard::ClipboardHandler, components::{Component, item_menu::ItemMenu, vault_menu::VaultMenu}, core::{DecryptedVaultItem, create_vault, create_vault_item, get_vault_items, get_vaults}, storage::{AppConfig, Vault}};

pub struct Tui<'a> {
    config: &'a mut AppConfig,
    apiclient: &'a mut ApiClient,
    clipboard: ClipboardHandler,
    exit: bool,
    vault_menu: VaultMenu,
    item_menu: ItemMenu,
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
    GetItems(Uuid),
    CopyItemName(String),
    CopyItemContent(String),
    CreateVault(String),
    CreateItem(String, String, Uuid),
    Exit,
}

pub enum ActionResponse {
    SyncVaults(Vec<Vault>),
    SyncItems(Vec<DecryptedVaultItem>, Uuid),
}

impl<'a> Tui<'a> {
    pub fn new(config: &'a mut AppConfig, apiclient: &'a mut ApiClient) -> anyhow::Result<Self> {
        Ok( Self { config, exit: false, apiclient, current_screen: Menu::Vaults, vault_menu: VaultMenu::new(), item_menu: ItemMenu::new(), clipboard: ClipboardHandler::new(crate::clipboard::SystemTypes::Linux)? })
    }

    pub async fn run(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        while !self.exit {
            self.handle_events().await?;
            terminal.draw(|frame| {
                match self.current_screen {
                    Menu::Vaults => { let _ = self.vault_menu.draw(frame, frame.area()); },
                    Menu::Items => { let _ = self.item_menu.draw(frame, frame.area()); },
                }
                
            })?;
        }
        Ok(())
    }

    async fn handle_events(&mut self) -> anyhow::Result<()> {
        let event = event::read()?;
        match self.current_screen {
            Menu::Vaults => {
                if let Some(action) = self.vault_menu.handle_events(event.clone())? {
                    self.handle_action(action).await?;
                };
            },
            Menu::Items => {
                if let Some(action) = self.item_menu.handle_events(event.clone())? {
                    self.handle_action(action).await?;
                }
            },
        }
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
                self.current_screen = Menu::Vaults;
                self.vault_menu.update(&ActionResponse::SyncVaults(vaults))?;
                
            },
            Action::GetItems(vault_id) => {
                let mut items: Vec<DecryptedVaultItem> = vec![];
                match get_vault_items(self.config, &vault_id, self.apiclient).await {
                    Ok(_items) => {
                        for v in _items {
                            items.push(DecryptedVaultItem { id: v.id, name: v.name, content: v.content });
                        }
                    },
                    Err(e) => println!("{}", e)
                }
                self.current_screen = Menu::Items;
                self.item_menu.update(&ActionResponse::SyncItems(items, vault_id))?;
                return Ok(())
                
            },
            Action::Exit => self.exit = true,
            Action::CreateVault(vault_name) => {
                create_vault(self.config, &vault_name, self.apiclient).await?;
            },
            Action::CopyItemName(name) => self.clipboard.copy_to_clipboard(&name)?,
            Action::CopyItemContent(content) => self.clipboard.copy_to_clipboard(&content)?,
            Action::CreateItem(name, content, vault_id) => {
                create_vault_item(self.config, &vault_id, &name, &content, self.apiclient).await?;
            }
        }
        Ok(())
    }


}