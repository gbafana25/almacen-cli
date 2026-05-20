use crate::{api::api_client, core::core_utilities::{create_device, create_vault, create_vault_item, get_devices, get_vault_items, get_vaults, login, signup}, encryption::encryption_helpers::{aes_decrypt, derive_kek}, storage::state_storage::AppConfig};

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
                let _ = create_vault_item(&mut app, password, vaults.get(0).unwrap().id, &mut apiclient).await;
                match get_vault_items(vaults.get(0).unwrap().id, &mut apiclient).await {
                    Ok(items) => {
                        match derive_kek(password, &mut app.client_state.auth_state.shared_secret.to_vec(), &app.client_state.auth_state.salt) {
                            Ok(hash) => {
                                for i in &items {
                                    println!("Item: {}, content: {}", i.name, String::from_utf8(aes_decrypt(aes_decrypt(hash.as_bytes().to_vec(), &app.client_state.auth_state.account_key.ciphertext, &app.client_state.auth_state.account_key.nonce).unwrap(), &i.ciphertext, &i.nonce).unwrap()).unwrap());
                                }
                            },
                            Err(e) => println!("{}", e)
                        }
                        
                    },
                    Err(e) => println!("{}", e)
                }
            },
            Err(e) => println!("{}", e)
        }
    }
    
    /* 
        let vault_req = CreateVaultRequest { name: String::from("vault1"), device_id: app.client_state.auth_state.device_id, user_id: app.client_state.auth_state.user_id };
        let _ = apiclient.create_vault(vault_req).await.unwrap();
        match apiclient.get_vaults(app.client_state.auth_state.user_id).await {
            Ok(vault_response) => {
                let vaultids: Vec<Uuid> = vault_response.iter().map(|v| v.id).collect();
                for vault in vault_response {
                    let _ = app.set_vault(vault.id, Vault { vault_name: vault.name, vault_key: aes_decrypt(hash.as_bytes().to_vec(), app.client_state.auth_state.account_key.ciphertext.to_string(), app.client_state.auth_state.account_key.nonce.to_string()).unwrap()});
                }
                
                let new_vault_item = aes_encrypt(aes_decrypt(hash.as_bytes().to_vec(), app.client_state.auth_state.account_key.ciphertext.to_string(), app.client_state.auth_state.account_key.nonce.to_string()).unwrap(), "test secret".as_bytes().to_vec()).unwrap();
                let _ = apiclient.create_item(CreateVaultItemRequest { name: String::from("item1"), vault_id: vaultids[0], encrypted_item: new_vault_item.ciphertext.to_string(), nonce: new_vault_item.nonce.to_string()}).await.unwrap();
                
                match apiclient.get_items(vaultids[0]).await {
                    Ok(vaultitems) => {
                        for i in vaultitems {
                            println!("Item name: {}, content: {}", i.name, String::from_utf8(aes_decrypt(aes_decrypt(hash.as_bytes().to_vec(), app.client_state.auth_state.account_key.ciphertext.to_string(), app.client_state.auth_state.account_key.nonce.to_string()).unwrap(), i.ciphertext, i.nonce).unwrap()).unwrap());
                        }
                    },
                    Err(e) => println!("{}", e)
                }
            },
            Err(e) => println!("{}", e)
        }
    */
    
}