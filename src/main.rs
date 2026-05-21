use crate::{api::api_client, core::core_utilities::{create_device, create_vault, create_vault_item, get_devices, get_vault_items, get_vaults, login, signup}, storage::state_storage::AppConfig};

pub mod api;
pub mod models;
pub mod storage;
pub mod encryption;
pub mod core;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let method = &args[1];
    let mut apiclient = api_client::ApiClient::new("http://localhost:8000".to_string()).unwrap();
    let mut app: AppConfig = AppConfig::new().unwrap();
    let password = "password";
    if method == "signup" {
        signup(&mut app, "test@test.com", password, &mut apiclient).await;
        login(&mut app, password, &mut apiclient).await;
        let _ = create_device(&mut app, "device_test1", &mut apiclient).await;

    } else {
        login(&mut app, password, &mut apiclient).await;
        let _ = get_devices(&mut app, &mut apiclient).await;
        let _ = create_vault(&mut app, "vault_2", &mut apiclient).await;

        match get_vaults(&mut app, password, &mut apiclient).await {
            Ok(vaults) => {
                for v in &vaults {
                    println!("Vault: {} ({}, Device: {})", v.name, v.id, v.created_by_device_id);
                    
                }
                let _ = create_vault_item(&mut app, password, vaults.get(0).unwrap().id, "item1", "test secret password", &mut apiclient).await;
                match get_vault_items(&mut app, vaults.get(0).unwrap().id, password, &mut apiclient).await {
                    Ok(items) => {
                        for d in &items {
                            println!("Item: {} ({}), Content: {}", d.name, d.id, d.content);
                        }
                    },
                    Err(e) => println!("{}", e)
                }
            },
            Err(e) => println!("{}", e)
        }
    }
    
}