use crate::{api::api_client, core::core_utilities::{create_device, create_vault, create_vault_item, get_devices, get_vault_items, get_vaults, login, signup, update_vault, update_vault_item}, storage::state_storage::AppConfig};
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

    #[arg(long, short, required_if_eq("action", "signup"), required_if_eq("action", "login"), required_if_eq("action", "get-vaults"), required_if_eq("action", "create-vault"), required_if_eq("action", "create-item"), required_if_eq("action", "get-items"))]
    password: Option<String>,

    #[arg(long, short, required_if_eq("action", "create-vault"), required_if_eq("action", "create-item"), required_if_eq("action", "get-items"))]
    vault_name: Option<String>,

    #[arg(long, required_if_eq("action", "create-item"))]
    secret_name: Option<String>,

    #[arg(long, required_if_eq("action", "create-item"))]
    secret_content: Option<String>,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let mut apiclient = api_client::ApiClient::new("http://localhost:8000".to_string()).unwrap();
    let mut app: AppConfig = AppConfig::new().unwrap();
    if args.action == "signup" {
        let password = args.password.unwrap().clone();
        signup(&mut app, &args.username.unwrap().to_string(), &password, &mut apiclient).await;
        login(&mut app, &password, &mut apiclient).await;
        let _ = create_device(&mut app, "device_test1", &mut apiclient).await;

    } else if args.action == "login" {
        login(&mut app, &args.password.unwrap().to_string(), &mut apiclient).await;
        let _ = get_devices(&mut app, &mut apiclient).await;
        println!("Device: {}", app.client_state.auth_state.device_id);

    } else if args.action == "create-vault" {
        let password = args.password.unwrap().clone();
        login(&mut app, &password, &mut apiclient).await;
        let _ = get_devices(&mut app, &mut apiclient).await;
        println!("Device: {}", app.client_state.auth_state.device_id);
        let _ = create_vault(&mut app, &args.vault_name.unwrap(), &mut apiclient).await;
    } else if args.action == "get-vaults" {
        let password = args.password.unwrap().clone();
        login(&mut app, &password, &mut apiclient).await;
        match get_vaults(&mut app, &password, &mut apiclient).await {
            Ok(_vaults) => {
                for v in app.client_state.vaults {
                    println!("Vault: {} ({})", v.1.vault_name, v.1.vault_id);
                }
            },
            Err(e) => println!("{}", e)
        }
    } else if args.action == "get-items" {
        let password = args.password.unwrap().clone();
        login(&mut app, &password, &mut apiclient).await;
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
        login(&mut app, &password, &mut apiclient).await;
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
    }
    
}