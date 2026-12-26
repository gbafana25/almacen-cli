use std::{env, io::{self, Read, Write}};

use crate::{api::{ApiClient, RemoteConfig}, clipboard::ClipboardHandler, core::{add_remote_config, create_device, create_vault, create_vault_item, get_all_remotes, get_devices, get_vault, get_vault_item, get_vault_items, get_vaults, login, set_current_remote, signup, update_vault, update_vault_item}, storage::AppConfig, tui::Tui};
use crate::encryption::generate_password;
use clap::{Parser, Subcommand};
use base64::prelude::*;
use log4rs::{Config, append::file::FileAppender, config::{Appender, Root}, encode::pattern::PatternEncoder};

mod api;
mod models;
mod storage;
mod encryption;
mod core;
mod clipboard;
mod tui;
mod components;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    action: Actions,
}

#[derive(Subcommand, Debug)]
enum Actions {
    Signup { email: String, password: String },
    Login { email: String },
    CreateVault { vault_name: String },
    GetVaults,
    UpdateVault { new_vault_name: String, current_vault_name: String },
    GetItems { vault_name: String },
    GetItem { item_name: String, vault_name: String },
    CreateItem { secret_name: String, vault_name: String, #[arg(conflicts_with = "generate")] secret_content: Option<String>, #[arg(long)] generate: bool },
    UpdateItem { old_secret_name: String, new_secret_name: String, new_secret_content: Option<String> },
    AddRemote { remote_name: String, url: String },
    GetRemotes,
    SwitchRemote { remote_name: String },
    SyncVault { remote1: String, remote2: String, vault_name: String },
    GetSecret,
    SetSecret { shared_secret: String },
    Tui,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    
    let mut clipboard_handler = ClipboardHandler::new(clipboard::SystemTypes::Linux).unwrap();

    let logpath = FileAppender::builder()
        .encoder(Box::new(PatternEncoder::new("{d(%Y-%m-%d %H:%M:%S %Z)(local)} - {l} - {m}\n")))
        .build(&env::var("ALMACEN_LOG").unwrap_or("log/almacen_output.log".to_owned())).unwrap();

    let logconfig = Config::builder()
        .appender(Appender::builder().build("logpath", Box::new(logpath)))
        .build(Root::builder().appender("logpath").build(log::LevelFilter::Info)).unwrap();

    log4rs::init_config(logconfig).unwrap();

    log::info!("Loading AppConfig...");

    let mut app: AppConfig = AppConfig::new(&env::var("ALMACEN_CONFIG").unwrap_or("local_data.redb".to_owned())).unwrap();
    
    let _ = app.get_device_id();
    let _ = app.get_jwt_token();
    let _ = app.get_salt();
    let _ = app.get_shared_secret();
    let _ = app.get_account_key();

    log::info!("Account info loaded");
    
    log::info!("Loading remote configs");
    let _ = get_all_remotes(&mut app);
    match add_remote_config(&mut app, &RemoteConfig { name: String::from("local"), base_url: String::from("http://localhost:8080"), jwt: String::from("") }) {
        Ok(_) => {},
        Err(e) => println!("{}", e)
    }
    let active_remote_config = app.client_state.remote_configs.get(&app.get_active_remote().unwrap_or(String::from("local"))).unwrap().clone();
    let mut apiclient = ApiClient::new(active_remote_config.base_url, active_remote_config.name, Some(app.client_state.auth_state.jwt.to_string())).unwrap();

    match &args.action {
        Actions::Signup { email, password } => {
            signup(&mut app, &email, &password, &mut apiclient).await;
            let _ = login(&mut app, &email, &password, &mut apiclient).await;
            let _ = create_device(&mut app, "device_test1", &mut apiclient).await;
        },
        Actions::Login { email } => {
            print!("Enter password: ");
            io::stdout().flush().expect("Error flushing stdout");
            let mut password_input = String::new();
            let _ = io::stdin().read_line(&mut password_input).expect("Error reading password");
            login(&mut app, email, password_input.trim(), &mut apiclient).await.expect("Error logging in");
            let _ = get_devices(&mut app, &mut apiclient).await;
            log::info!("Using device: {}", app.client_state.auth_state.device_id);
               
        },
        Actions::CreateVault { vault_name } => {
            create_vault(&mut app, vault_name, &mut apiclient).await.expect("Error creating vault");
            log::info!("Vault created: {}", vault_name);
        },
        Actions::GetVaults => {
            get_vaults(&mut app, &mut apiclient).await.expect("Error getting vaults");
            for v in app.client_state.vaults {
                println!("Vault: {} ({})", v.1.vault_name, v.1.vault_id);
                log::info!("Vault retrieved: {} ({})", v.1.vault_name, v.1.vault_id);
            }
        },
        Actions::UpdateVault { new_vault_name, current_vault_name } => {
            let _ = get_vaults(&mut app, &mut apiclient).await;
            let vault_to_edit = app.client_state.vaults.get(current_vault_name).unwrap().clone();
            let _ = update_vault(&mut app, &new_vault_name, vault_to_edit.to_owned(), &mut apiclient).await;
            log::info!("Vault {} updated", new_vault_name);
        },
        Actions::GetItems { vault_name} => {
            let _ = app.get_vault(vault_name);
            let vault = app.client_state.vaults.get(vault_name).expect("Unable to load vault");
                
            let vault_id = vault.vault_id;
            get_vault(&mut app, &vault_id, &mut apiclient).await.expect("Failed to fetch vault info");
            let items = get_vault_items(&mut app, &vault_id, &mut apiclient).await.expect("Unable to fetch items");
            for i in items {
                log::info!("Item retrieved: {}", i.name);
                println!("Item: {} ({}), Content: {}", i.name, i.id, i.content);
            }
        },
        Actions::GetItem { item_name, vault_name } => {
            let _ = app.get_vault(vault_name);
            let _ = app.get_item_ids();
            let item_id = app.client_state.item_ids.get(item_name).unwrap().clone();
            let item = get_vault_item(&mut app, &item_id, &mut apiclient).await.expect("Error getting item");
            println!("{} ({}): {}", item.name, item.id, item.content);
            log::info!("copying item to clipboard: {}", item.name);
            let _ = clipboard_handler.copy_to_clipboard(&item.content);
               
        },
        Actions::CreateItem { secret_name, vault_name, secret_content, generate } => {
            let _ = get_vaults(&mut app, &mut apiclient).await;
            let selected_vault = app.client_state.vaults.get(vault_name).unwrap();
            let vault_id = selected_vault.vault_id;
            let secret_data = if *generate {
                generate_password()
            } else {
                match secret_content {
                    Some(content) => content.to_string(),
                    None => {
                        let mut buffer = String::new();
                        let _ = io::stdin().read_to_string(&mut buffer).unwrap();
                        buffer
                    }
                }
            };
            create_vault_item(&mut app, &vault_id, secret_name, &secret_data, &mut apiclient).await.unwrap();
            log::info!("New item created: {}", secret_name);
        },
        Actions::UpdateItem { old_secret_name, new_secret_name, new_secret_content } => {
            let _ = app.get_item_ids();
            let current_vault_item_id = app.client_state.item_ids.get(old_secret_name).unwrap().clone();
            let item_to_update = get_vault_item(&mut app, &current_vault_item_id, &mut apiclient).await.unwrap();
            match new_secret_content {
                Some(new_content) => {
                    let _ = update_vault_item(&mut app, item_to_update.id, new_secret_name, new_content, &mut apiclient).await.unwrap();
                },
                None => {
                    let mut buffer = String::new();
                    let _ = io::stdin().read_to_string(&mut buffer).unwrap();
                    let _ = update_vault_item(&mut app, item_to_update.id, new_secret_name, &buffer, &mut apiclient).await.unwrap();
                },
            }

            log::info!("Item {} updated", new_secret_name);
            
        },
        Actions::AddRemote { remote_name, url } => {
            let _ = get_all_remotes(&mut app);
            let full_conn_str = format!("{}", url);
            match add_remote_config(&mut app, &RemoteConfig { name: remote_name.to_string(), base_url: full_conn_str, jwt: String::from("") }) {
                Ok(_) => {},
                Err(e) => println!("{}", e)
            }
        },
        Actions::GetRemotes => {
            match get_all_remotes(&mut app) {
                Ok(_) => {
                    for r in app.client_state.remote_configs {
                        if r.0 == apiclient.remote_config.name {
                            println!("Current => {}: {}", r.0, r.1.base_url);
                        } else {
                            println!("{}: {}", r.0, r.1.base_url);
                        }
                        
                    }
                },
                Err(e) => println!("{}", e)
            }
        },
        Actions::SwitchRemote { remote_name } => {
            let _ = app.get_remote_configs();
            let config = app.client_state.remote_configs.get(remote_name).unwrap().clone();
            set_current_remote(RemoteConfig { name: config.name, base_url: config.base_url, jwt: config.jwt }, &mut apiclient).await.expect("Unable to switch to remote");
            let _ = app.set_active_remote(remote_name.to_string()).expect("Unable to set active remote");
        },
        Actions::SyncVault { remote1, remote2, vault_name } => {
            let _ = app.get_remote_configs();
            let config = app.client_state.remote_configs.get(remote1).unwrap().clone();
            set_current_remote(RemoteConfig { name: config.name, base_url: config.base_url, jwt: config.jwt }, &mut apiclient).await.unwrap();
     
                let _ = app.set_active_remote(remote1.to_string());
                // get all vault items
                let _ = app.get_vault(vault_name);
                let vault = app.client_state.vaults.get(vault_name).expect("Failed to get vault from local storage");
                    
                let vault_id = vault.vault_id;
                get_vault(&mut app, &vault_id, &mut apiclient).await.expect("Failed to fetch vault info");
                    
                match get_vault_items(&mut app, &vault_id, &mut apiclient).await {
                    Ok(items) => {
                        // switch to remote2 and copy
                        let _ = app.get_remote_configs();
                        let config = app.client_state.remote_configs.get(remote2).unwrap().clone();
                        set_current_remote(RemoteConfig { name: config.name, base_url: config.base_url, jwt: config.jwt }, &mut apiclient).await.expect("Unable to switch to remote");
                        let _ = app.set_active_remote(remote2.to_string()).expect("Unable to set active remote");

                        // create a new vault on second remote
                        match create_vault(&mut app, vault_name, &mut apiclient).await {
                            Ok(_) => {},
                            Err(_) => {},
                        }
                        let _ = get_vaults(&mut app, &mut apiclient).await;
                        let selected_vault = app.client_state.vaults.get(vault_name).unwrap();
                        let vault_id = selected_vault.vault_id;
                        
                        // copy all items into new vault
                        for i in items {
                            create_vault_item(&mut app, &vault_id, &i.name, &i.content, &mut apiclient).await.expect("Error copying item");    
                        }
                    },
                    Err(e) => println!("{}", e)
                }
        },
        Actions::GetSecret => {
            qr2term::print_qr(BASE64_STANDARD.encode(app.client_state.auth_state.shared_secret.to_vec())).expect("Error outputting QR code");
            println!("Secret (base64): {}", BASE64_STANDARD.encode(app.client_state.auth_state.shared_secret.to_vec()));
        },
        Actions::SetSecret { shared_secret } => {
            let _ = app.set_shared_secret(BASE64_STANDARD.decode(shared_secret).unwrap());
            let _ = app.get_shared_secret();
        }
        Actions::Tui => {
            let mut terminal = Tui::new(&mut app, &mut apiclient).unwrap();
            let mut term_object = ratatui::init();
            terminal.run(&mut term_object).await.unwrap();
            
        }
    }
}
