use std::sync::Arc;

use crate::{api::api_client, encryption::encryption_helpers::{aes_decrypt, aes_encrypt, derive_kek, generate_account_key, generate_salt, generate_secret_key}, models::{device::CreateDeviceRequest, user::{LoginRequest, SignupRequest}, vault::CreateVaultRequest, vault_item::CreateVaultItemRequest}, storage::state_storage::{AppConfig, Vault}};
use base64::prelude::*;
use uuid::Uuid;

pub mod api;
pub mod models;
pub mod storage;
pub mod encryption;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let method = &args[1];
    let mut apiclient = api_client::ApiClient::new("http://localhost:8000".to_string()).unwrap();
    let mut salt = Arc::new(vec![]);
    let mut app: AppConfig = AppConfig::new().unwrap();
    if method == "signup" {
        salt = Arc::from(generate_salt());

        {
            let _ = app.set_shared_secret(generate_secret_key());
            let _ = app.set_salt(salt.to_vec());
            let _ = app.get_shared_secret();
            let _ = app.get_salt();

        }

    } else {
        let _ = app.get_shared_secret();
        let _ = app.get_salt();
        let _ = app.get_user_id();
        let _ = app.get_account_key();
    }
    

    let password: String = String::from("testpassword");
    
    
    match derive_kek(&password, &mut app.client_state.auth_state.shared_secret.to_vec(), &app.client_state.auth_state.salt.to_vec()) {
        Ok(hash) => {
            if method == "signup" {
                let account_key = generate_account_key();
                let enc_account_key = aes_encrypt(hash.as_bytes().to_vec(), account_key).unwrap();
                let signup_account_key = enc_account_key.clone();
                let signup_req = SignupRequest { email: String::from("test@email.com"), password: String::from("testpassword"), account_key: signup_account_key.ciphertext.to_string(), acct_key_nonce: signup_account_key.nonce.to_string(), salt: BASE64_STANDARD.encode(salt.to_vec())};
                match apiclient.signup(signup_req).await {
                    Ok(resp) => {
                        println!("Account created, user id: {}", resp.id);
                        let _ = app.set_user_id(resp.id);
                        let _ = app.set_account_key(enc_account_key);
                    },
                    Err(e) => {
                        println!("{}", e)
                    }
                }
            } else {
                let login_req = LoginRequest { id: app.client_state.auth_state.user_id, password: String::from("testpassword")};
                
                match apiclient.login(login_req).await {
                    Ok(_resp) => {
                        let _ = apiclient.create_device(CreateDeviceRequest { name: String::from("device1"), user_id: app.client_state.auth_state.user_id}).await;
                        let resp = apiclient.get_devices(app.client_state.auth_state.user_id).await.unwrap();
                        let _ = app.set_device_id(resp.get(0).unwrap().id);
                        let _ = app.get_device_id();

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
                        
                    },
                    Err(e) => println!("{}", e),
                }
                
            }
        },
        Err(e) => println!("{}", e),
    }
    
}