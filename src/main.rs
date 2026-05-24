use crate::{api::api_client, core::core_utilities::{create_device, create_vault, create_vault_item, get_devices, get_vault_items, get_vaults, login, signup, update_vault, update_vault_item}, storage::state_storage::{AppConfig}};
use clap::Parser;

pub mod api;
pub mod models;
pub mod storage;
pub mod encryption;
pub mod core;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long, short)]
    action: String,

    #[arg(long, short, required_if_eq("action", "signup"))]
    username: Option<String>,

    #[arg(long, short, required_if_eq("action", "signup"), required_if_eq("action", "login"), required_if_eq("action", "get-vaults"), required_if_eq("action", "create-vault"), required_if_eq("action", "create-item"), required_if_eq("action", "get-items"), required_if_eq("action", "update-item"))]
    password: Option<String>,

    #[arg(long, short, required_if_eq("action", "create-vault"), required_if_eq("action", "create-item"), required_if_eq("action", "get-items"), required_if_eq("action", "update-item"))]
    vault_name: Option<String>,

    #[arg(long, short, required_if_eq("action", "update-vault"))]
    new_vault_name: Option<String>,

    #[arg(long, required_if_eq("action", "create-item"), required_if_eq("action", "create-item"), required_if_eq("action", "update-item"))]
    secret_name: Option<String>,

    #[arg(long, required_if_eq("action", "create-item"), required_if_eq("action", "create-item"), required_if_eq("action", "update-item"))]
    secret_content: Option<String>,

    #[arg(long, required_if_eq("action", "update-item"))]
    old_secret_name: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let mut app: AppConfig = AppConfig::new().unwrap();
    let _ = app.get_device_id();
    let _ = app.get_jwt_token();
    let _ = app.get_salt();
    let _ = app.get_shared_secret();
    let _ = app.get_account_key();
    let mut apiclient = api_client::ApiClient::new("http://localhost:8000".to_string(), Some(app.client_state.auth_state.jwt.to_string())).unwrap();
    
    
    if args.action == "signup" {
        let password = args.password.unwrap().clone();
        signup(&mut app, &args.username.unwrap().to_string(), &password, &mut apiclient).await;
        let _ = login(&mut app, &password, &mut apiclient).await;
        let _ = create_device(&mut app, "device_test1", &mut apiclient).await;

    } else if args.action == "login" {
        let _ = login(&mut app, &args.password.unwrap().to_string(), &mut apiclient).await;
        let _ = get_devices(&mut app, &mut apiclient).await;
        println!("Device: {}", app.client_state.auth_state.device_id);

    } else if args.action == "create-vault" {
        let _ = create_vault(&mut app, &args.vault_name.unwrap(), &mut apiclient).await;
    } else if args.action == "get-vaults" {
        let password = args.password.unwrap().clone();
        match get_vaults(&mut app, &password, &mut apiclient).await {
            Ok(_vaults) => {
                for v in app.client_state.vaults {
                    println!("Vault: {} ({})", v.1.vault_name, v.1.vault_id);
                }
            },
            Err(e) => println!("{}", e)
        }
    } else if args.action == "update-vault" {
        let password = args.password.unwrap().clone();
        let current_vault_name = args.vault_name.unwrap();
        let new_vault_name = args.new_vault_name.unwrap();
        let _ = get_vaults(&mut app, &password, &mut apiclient).await;
        let vault_to_edit = app.client_state.vaults.get(&current_vault_name).unwrap().clone();
        let _ = update_vault(&mut app, &new_vault_name, vault_to_edit.to_owned(), &mut apiclient).await;
        
    } else if args.action == "get-items" {
        let password = args.password.unwrap().clone();
        let vault_name = args.vault_name.unwrap().clone();
        let _ = app.get_vault(&vault_name);
        let selected_vault = app.client_state.vaults.get(&vault_name).unwrap();
        let vault_id = selected_vault.vault_id;
        match get_vault_items(&mut app, &vault_id, &password, &mut apiclient).await {
            Ok(items) => {
                for i in items {
                    println!("Item: {} ({}), Content: {}", i.name, i.id, i.content);
                }
            },
            Err(e) => println!("{}", e)
        }
    } else if args.action == "create-item" {
        let password = args.password.unwrap().clone();
        match get_vaults(&mut app, &password, &mut apiclient).await {
            Ok(_vaults) => {
                for v in &app.client_state.vaults {
                    println!("Vault: {} ({})", v.1.vault_name, v.1.vault_id);
                }
            },
            Err(e) => println!("{}", e)
        }
        let selected_vault = app.client_state.vaults.get(&args.vault_name.unwrap()).unwrap();
        let vault_id = selected_vault.vault_id;
        let _ = create_vault_item(&mut app, &password, &vault_id, &args.secret_name.unwrap(), &args.secret_content.unwrap(), &mut apiclient).await.unwrap();
    } else if args.action == "update-item" {
        let password = args.password.unwrap().clone();
        let old_name = args.old_secret_name.unwrap().clone();
        let new_name = args.secret_name.unwrap().clone();
        let new_secret = args.secret_content.unwrap().clone();
        match get_vaults(&mut app, &password, &mut apiclient).await {
            Ok(_vaults) => {
                for v in &app.client_state.vaults {
                    println!("Vault: {} ({})", v.1.vault_name, v.1.vault_id);
                }
            },
            Err(e) => println!("{}", e)
        }
        let vault_name = args.vault_name.unwrap().clone();
        let vault_id = app.client_state.vaults.get(&vault_name).unwrap().vault_id;

        match get_vault_items(&mut app, &vault_id, &password, &mut apiclient).await {
            Ok(items) => {
                for i in &items {
                    if i.name == old_name {
                        let _ = update_vault_item(&mut app, i.id, &new_name, &new_secret, &password, &mut apiclient).await;
                    }
                }
                
            },
            Err(e) => println!("{}", e)
        }

        

    }
    
}