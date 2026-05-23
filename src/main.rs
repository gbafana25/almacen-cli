use crate::{api::api_client, core::core_utilities::{create_device, create_vault, create_vault_item, get_devices, get_vault_items, get_vaults, login, signup, update_vault, update_vault_item}, storage::state_storage::AppConfig};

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
            Ok(_vaults) => {
                for v in &app.client_state.vaults {
                    println!("Vault: {} ({})", v.0, v.1.vault_name);
                    
                }
                let chosen_vault_id = &app.client_state.vault_ids[0].clone();
                let _ = create_vault_item(&mut app, password, chosen_vault_id, "item1", "test secret password", &mut apiclient).await;
                match get_vault_items(&mut app, chosen_vault_id, password, &mut apiclient).await {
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
    
        // change vault name and/or associated device (may include other metadata in the future)
        {
            let chosen_vault_id = app.client_state.vault_ids[0].clone();
            let chosen_vault = app.client_state.vaults.get(&chosen_vault_id).unwrap().clone();
            let dev_id = app.client_state.auth_state.device_id.clone();
            let _ = update_vault(&mut app, chosen_vault_id, "new_vault_name", dev_id, chosen_vault, &mut apiclient).await;
            
            match get_vaults(&mut app, password, &mut apiclient).await {
                Ok(_vaults) => {
                    for v in &app.client_state.vaults {
                        println!("Vault: {} ({})", v.0, v.1.vault_name);
                    }
                },
                Err(e) => println!("{}", e)
            }
        }

        // update a vault item's name and content
        {
            let chosen_vault_id = app.client_state.vault_ids[0].clone();
            match get_vault_items(&mut app, &chosen_vault_id, password, &mut apiclient).await {
                Ok(items) => {
                    for d in &items {
                        println!("Item: {} ({}), Content: {}", d.name, d.id, d.content);
                    }

                    let chosen_item = items[0].id;
                    let _ = update_vault_item(&mut app, chosen_item, "new_item", "new password here", password, &mut apiclient).await;
                },
                Err(e) => println!("{}", e)
            }
        }
        
        // refetch and print out modified vault items
        {
            let chosen_vault_id = app.client_state.vault_ids[0].clone();
            match get_vault_items(&mut app, &chosen_vault_id, password, &mut apiclient).await {
                Ok(items) => {
                    for d in &items {
                        println!("Item: {} ({}), Content: {}", d.name, d.id, d.content);
                    }
                },
                Err(e) => println!("{}", e)
            }
        }

    }
    
}