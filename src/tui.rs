use ratatui::{DefaultTerminal, crossterm::event::{self}};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{api::{ApiClient, RemoteConfig}, clipboard::ClipboardHandler, components::{Component, item_menu::ItemMenu, login_menu::LoginMenu, remote_source_menu::RemoteSourceMenu, vault_menu::VaultMenu}, core::{DecryptedVaultItem, create_vault, create_vault_item, get_all_remotes, get_vault_item, get_vault_items, get_vaults, login, set_current_remote, update_vault, update_vault_item}, storage::{AppConfig, Vault}};

pub struct Tui<'a> {
    config: &'a mut AppConfig,
    apiclient: &'a mut ApiClient,
    clipboard: ClipboardHandler,
    exit: bool,
    vault_menu: VaultMenu,
    item_menu: ItemMenu,
    remote_source_menu: RemoteSourceMenu,
    login_menu: LoginMenu,
    current_screen: Menu,
    
}

#[derive(Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Menu {
    #[default]
    Vaults,
    Items,
    Remotes,
    Login,
}

#[derive(Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    #[default]
    GetVaults,
    GetItems(Uuid),
    CopyItemName(String),
    CopyItemContent(String),
    CreateVault(String),
    EditVault(String, String),
    CreateItem(String, String, Uuid),
    EditItem(String, String, String),
    GetRemotes,
    SwitchRemote(String),
    Login(String),
    Exit,
}

pub enum ActionResponse {
    SyncVaults(Vec<Vault>),
    SyncItems(Vec<DecryptedVaultItem>, Uuid),
    SyncRemotes(Vec<RemoteConfig>, RemoteConfig),
    ResponseError(String), // error message
}

impl<'a> Tui<'a> {
    pub fn new(config: &'a mut AppConfig, apiclient: &'a mut ApiClient) -> anyhow::Result<Self> {
        Ok( Self { config, exit: false, apiclient, current_screen: Menu::Login, vault_menu: VaultMenu::new(), item_menu: ItemMenu::new(), remote_source_menu: RemoteSourceMenu::new(), login_menu: LoginMenu::new(), clipboard: ClipboardHandler::new(crate::clipboard::SystemTypes::Linux)? })
    }

    pub async fn run(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        
        terminal.draw( | frame | {
            let _ = self.login_menu.draw(frame, frame.area());
        })?;
        while !self.exit {
            self.handle_events().await?;
            terminal.draw(|frame| {
                match self.current_screen {
                    Menu::Vaults => { let _ = self.vault_menu.draw(frame, frame.area()); },
                    Menu::Items => { let _ = self.item_menu.draw(frame, frame.area()); },
                    Menu::Remotes => { let _ = self.remote_source_menu.draw(frame,frame.area()); },
                    Menu::Login => { let _ = self.login_menu.draw(frame, frame.area()); }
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
            Menu::Remotes => {
                if let Some(action) = self.remote_source_menu.handle_events(event.clone())? {
                    self.handle_action(action).await?;
                }
            },
            Menu::Login => {
                if let Some(action) = self.login_menu.handle_events(event.clone())? {
                    self.handle_action(action).await?;
                }
            }
        }
        Ok(())
    }

    async fn handle_action(&mut self, actions: Vec<Action>) -> anyhow::Result<()> {
        for action in actions {
        
            match action {
                Action::GetVaults => {
                    let mut vaults: Vec<Vault> = vec![];
                    match get_vaults(self.config, self.apiclient).await {
                        Ok(_vaults) => {
                            for (_index, v) in self.config.client_state.vaults.iter().enumerate() {
                                vaults.push(Vault { vault_name: v.0.to_string(), vault_id: v.1.vault_id, vault_key: vec![] });
                            }
                            
                            self.current_screen = Menu::Vaults;
                            self.vault_menu.screen_mode = crate::components::vault_menu::VaultScreenMode::Query;
                            self.vault_menu.search_input.clear();
                            self.vault_menu.update(&ActionResponse::SyncVaults(vaults))?;
                        },
                        Err(e) => {
                            self.current_screen = Menu::Vaults;
                            self.vault_menu.screen_mode = crate::components::vault_menu::VaultScreenMode::Error;
                            self.vault_menu.update(&ActionResponse::ResponseError(e.to_string()))?;
                        }
                    }

                    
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
                    self.vault_menu.input_value.clear();
                },
                Action::EditVault(new_vault_name, current_vault_name) => {
                    let _ = get_vaults(self.config, self.apiclient).await;
                    let vault_to_edit = self.config.client_state.vaults.get(&current_vault_name).unwrap().clone();
                    let _ = update_vault(self.config, &new_vault_name, vault_to_edit.to_owned(), self.apiclient).await;
                },
                Action::CopyItemName(name) => self.clipboard.copy_to_clipboard(&name)?,
                Action::CopyItemContent(content) => self.clipboard.copy_to_clipboard(&content)?,
                Action::CreateItem(name, content, vault_id) => {
                    create_vault_item(self.config, &vault_id, &name, &content, self.apiclient).await?;
                },
                Action::EditItem(old_secret_name, new_secret_name, new_secret_content) => {
                    let _ = self.config.get_item_ids();
                    let current_vault_item_id = self.config.client_state.item_ids.get(&old_secret_name).unwrap().clone();
                    let item_to_update = get_vault_item(self.config, &current_vault_item_id, self.apiclient).await.unwrap();
                    let _ = update_vault_item(self.config, item_to_update.id, &new_secret_name, &new_secret_content, self.apiclient).await.unwrap();
                },
                Action::GetRemotes => {
                    get_all_remotes(self.config).expect("Unable to fetch remote sources");
                    let mut remote_vec = vec![];
                    for r in self.config.client_state.remote_configs.clone() {
                        remote_vec.push(r.1);
                    }
                    self.current_screen = Menu::Remotes;
                    self.remote_source_menu.update(&ActionResponse::SyncRemotes(remote_vec, self.apiclient.remote_config.clone()))?;
                },
                Action::Login(password) => {
                    let _ = self.config.get_user_email();
                    let email = self.config.client_state.auth_state.user_email.clone();
                    //let password = self.config.client_state.auth_state.password.clone();
                    login(self.config, &email, &password, self.apiclient).await.expect("Error logging in");
                }
                Action::SwitchRemote(remote_name) => {
                    self.config.get_remote_configs()?;
                    let config = self.config.client_state.remote_configs.get(&remote_name).unwrap().clone();
                    set_current_remote(RemoteConfig { name: config.name, base_url: config.base_url, jwt: config.jwt }, self.apiclient).await.expect("Unable to switch to remote");
                    self.config.set_active_remote(remote_name.to_string())?;
                    get_all_remotes(self.config).expect("Unable to fetch remote sources");
                    let mut remote_vec = vec![];
                    for r in self.config.client_state.remote_configs.clone() {
                        remote_vec.push(r.1);
                    }
                    self.remote_source_menu.current_remote = self.apiclient.remote_config.clone();
                }
            }
        }
        Ok(())
    }


}