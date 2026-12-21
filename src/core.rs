use std::sync::Arc;
use base64::prelude::*;
use uuid::Uuid;

use crate::{api::{ApiClient, RemoteConfig}, encryption::{aes_decrypt, aes_encrypt, derive_kek, generate_account_key, generate_salt, generate_secret_key}, models::{device::{CreateDeviceRequest, DeviceResponse}, user::{LoginRequest, SignupRequest}, vault::{CreateVaultRequest, EditVaultRequest, VaultResponse}, vault_item::{CreateVaultItemRequest, EditVaultItemRequest}}, storage::{AppConfig, EncryptedItem, Vault}};

#[derive(Clone, Debug)]
pub struct DecryptedVaultItem {
    pub id: Uuid,
    pub name: String,
    pub content: String,
}

pub fn add_remote_config(app: &mut AppConfig, config: &RemoteConfig) -> anyhow::Result<()> {
    app.client_state.remote_configs.insert(config.name.clone(), config.clone());
    match app.set_remote_config() {
        Ok(_) => {
            Ok(())
        },
        Err(e) => Err(e.into()),
    }
}

pub fn get_all_remotes(app: &mut AppConfig) -> anyhow::Result<()> {
    match app.get_remote_configs() {
        Ok(_) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub async fn signup(app: &mut AppConfig, email: &str, password: &str, apiclient: &mut ApiClient) {

    // for all generated secrets, check if there is an existing one before generating
    {
        let _ = app.get_shared_secret();
        let _ = app.get_salt();
        if app.client_state.auth_state.shared_secret.is_empty() {
            let _ = app.set_shared_secret(generate_secret_key());
            let _ = app.get_shared_secret();
        }

        if app.client_state.auth_state.salt.is_empty() {
            let salt = Arc::new(generate_salt());
            let _ = app.set_salt(salt.to_vec());
            let _ = app.get_salt();
        }
    }

    let salt = app.client_state.auth_state.salt.clone();
    match derive_kek(password, &mut app.client_state.auth_state.shared_secret.to_vec(), &salt) {
        Ok(hash) => {
            let _ = app.get_account_key();
            if app.client_state.auth_state.account_key.ciphertext.is_empty() {
                let account_key = generate_account_key();
                let _ = app.set_account_key(aes_encrypt(hash.as_bytes().to_vec(), account_key).unwrap());
                let _ = app.get_account_key();
            }
            
            let signup_account_key = &mut app.client_state.auth_state.account_key;
            let signup_req = SignupRequest { email: String::from(email), password: String::from(password), account_key: signup_account_key.ciphertext.to_string(), acct_key_nonce: signup_account_key.nonce.to_string(), salt: BASE64_STANDARD.encode(salt.to_vec())};
            match apiclient.signup(signup_req).await {
                Ok(resp) => {
                    println!("Account created, user id: {}", resp.id);
                    log::info!("Signup succeeded, user {} created", resp.id);
                    let _ = app.set_user_id(resp.id);
                    let _ = app.set_user_email(&resp.email);
                },
                Err(e) => {
                    println!("{}", e)
                }
            }
        },
        Err(e) => println!("{}", e)
    }

}

pub async fn login(app: &mut AppConfig, email: &str, password: &str, apiclient: &mut ApiClient) -> anyhow::Result<()> {
    let login_req = LoginRequest { email: String::from(email), password: String::from(password)};
    log::info!("Starting login request...");
    match apiclient.login(login_req).await {
        Ok(_resp) => {
            log::info!("Login successful, loading account data");
            let jwt = _resp.jwt.clone();
            app.set_user_email(email)?;
            app.set_password(password)?;
            app.set_salt(BASE64_STANDARD.decode(_resp.salt)?)?;
            app.set_account_key(EncryptedItem { ciphertext: Arc::new(_resp.account_key), nonce: Arc::new(_resp.acct_key_nonce) })?;
            app.set_user_id(_resp.id)?;
            let config_name = app.get_active_remote().unwrap_or(String::from("local"));
            let mut active_config: RemoteConfig = app.client_state.remote_configs.get(&config_name).unwrap().clone();
            active_config.jwt = jwt;
            app.client_state.remote_configs.insert(config_name, active_config.clone());
            let _ = app.set_remote_config();
            app.get_shared_secret()?;
            app.get_salt()?;
            app.get_user_id()?;
            app.get_account_key()?;

            match derive_kek(&password, &mut app.client_state.auth_state.shared_secret.to_vec(), &app.client_state.auth_state.salt.to_vec()) {
                Ok(_hash) => {
                    Ok(app.set_jwt_token(&_resp.jwt)?)
                },
                Err(e) => Err(e.into()),
            }
            
        },
        Err(e) => Err(e.into())
    }
}

pub async fn set_current_remote(config: RemoteConfig, apiclient: &mut ApiClient) -> anyhow::Result<()> {
    apiclient.remote_config = config;
    Ok(())
}

pub async fn create_device(app: &mut AppConfig, device_name: &str, apiclient: &mut ApiClient) -> anyhow::Result<()> {
    apiclient.create_device(CreateDeviceRequest { name: String::from(device_name), user_id: app.client_state.auth_state.user_id}).await?;
    Ok(())
}

pub async fn get_devices(app: &mut AppConfig, apiclient: &mut ApiClient) -> anyhow::Result<Vec<DeviceResponse>> {
    let devices = apiclient.get_devices().await?;
    app.set_device_id(devices.get(0).ok_or_else(|| anyhow::anyhow!("Unable to retrieve device id")).unwrap().id)?;
    app.get_device_id()?;
    Ok(devices)
}

pub async fn create_vault(app: &mut AppConfig, vault_name: &str, apiclient: &mut ApiClient) -> anyhow::Result<()> {
    let vault_req = CreateVaultRequest { name: String::from(vault_name), device_id: app.client_state.auth_state.device_id };
    let vault_response = apiclient.create_vault(vault_req).await?;
    app.set_vault(&vault_name.to_string(), Vault { vault_name: vault_response.name, vault_id: vault_response.id, vault_key: vec![] })?;
    app.get_vault(&vault_name.to_string())?;
    log::info!("Vault {} created", vault_name);
    Ok(())
}

pub async fn get_vaults(app: &mut AppConfig, apiclient: &mut ApiClient) -> anyhow::Result<Vec<VaultResponse>> {
    log::info!("Requesting user vaults...");
    match apiclient.get_vaults().await {
        Ok(vault_response) => {
            log::info!("Sucessfully fetched vaults");
            app.client_state.vault_ids.clear();
            app.client_state.vaults.clear();
            for vault in &vault_response {
                match app.set_vault(&vault.name, Vault { vault_name: vault.name.clone(), vault_id: vault.id, vault_key: vec![] }) {
                    Ok(_) => {},
                    Err(e) => {
                        println!("{}", e);
                        log::error!("Error setting vault {}: {}", vault.name, e);
                    },
                }
                match app.get_vault(&vault.name) {
                    Ok(_) => {},
                    Err(e) => {
                        println!("{}", e);
                        log::error!("Error refreshing vault {} data: {}", vault.name, e);
                    },
                }
                app.client_state.vault_ids.push(vault.id);
            }
            return Ok(vault_response);
       
        },
        Err(e) => Err(e.into())
    }
       
}

pub async fn get_vault(app: &mut AppConfig, vault_id: &Uuid, apiclient: &mut ApiClient) -> anyhow::Result<VaultResponse> {
    match apiclient.get_vault_by_id(vault_id).await {
        Ok(vault) => {
            app.set_vault(&vault.name, Vault { vault_name: vault.name.clone(), vault_id: vault.id, vault_key: vec![] })?;
            app.get_vault(&vault.name)?;
            log::info!("Retreived vault {}", vault.name);
            return Ok(vault);
        },
        Err(e) => {
            log::error!("Error getting vault {}: {}", vault_id, e);
            Err(e.into())
        },
    }
}

pub async fn update_vault(app: &mut AppConfig, new_name: &str, vault: Vault, apiclient: &mut ApiClient) -> anyhow::Result<()> {
    let vault_response = apiclient.update_vault(EditVaultRequest { name: new_name.to_string(), device_id: app.client_state.auth_state.device_id }, &vault.vault_id).await?;
    // remove stale vault data (end up with 2 entries)
    let _ = app.set_vault(&vault_response.name.clone(), Vault { vault_name: vault_response.name.clone(), vault_id: vault.vault_id, vault_key: vault.vault_key.to_vec() });
    let _ = app.get_vault(&vault_response.name);
    let _ = app.remove_vault(&vault.vault_name);

    log::info!("Vault {} updated", vault.vault_name);
    Ok(())
}

pub async fn create_vault_item(app: &mut AppConfig, vault_id: &Uuid, name: &str, content: &str, apiclient: &mut ApiClient) -> anyhow::Result<()> {
    let hash = derive_kek(&app.client_state.auth_state.password, &mut app.client_state.auth_state.shared_secret.to_vec(), &mut app.client_state.auth_state.salt.to_vec())?;
    let decrypted_key = aes_decrypt(hash.as_bytes().to_vec(), &app.client_state.auth_state.account_key.ciphertext, &app.client_state.auth_state.account_key.nonce).unwrap();
    let new_vault_item = aes_encrypt(decrypted_key, content.as_bytes().to_vec()).unwrap();
    let item_response = apiclient.create_item(CreateVaultItemRequest { name: String::from(name), vault_id: *vault_id, encrypted_item: new_vault_item.ciphertext.to_string(), nonce: new_vault_item.nonce.to_string()}).await?;
    app.client_state.item_ids.insert(item_response.name, item_response.id);
    let _ = app.set_item_ids();

    log::info!("Vault created: {} - {}", name, vault_id);
    Ok(())

}

pub async fn get_vault_items(app: &mut AppConfig, vault_id: &Uuid, apiclient: &mut ApiClient) -> anyhow::Result<Vec<DecryptedVaultItem>> {
    let encrypted_vault_items = apiclient.get_items(*vault_id).await?;
    match derive_kek(&app.client_state.auth_state.password, &mut app.client_state.auth_state.shared_secret.to_vec(), &app.client_state.auth_state.salt) {
        Ok(hash) => {
            let mut decrypteditems: Vec<DecryptedVaultItem> = vec![];
            for i in &encrypted_vault_items {
                decrypteditems.push(DecryptedVaultItem { id: i.id, name: i.name.clone(), content: String::from_utf8(aes_decrypt(aes_decrypt(hash.as_bytes().to_vec(), &app.client_state.auth_state.account_key.ciphertext, &app.client_state.auth_state.account_key.nonce).unwrap(), &i.ciphertext, &i.nonce).unwrap()).unwrap() });
                app.client_state.item_ids.insert(i.name.clone(), i.id);
            }
            app.set_item_ids()?;
            log::info!("Successfully decrypted items for vault {}", vault_id);
            return Ok(decrypteditems);
        },
        Err(e) => {
            log::error!("Error decrypting items for vault {}: {}", vault_id, e);
            Err(e)
        }
    }
}

pub async fn get_vault_item(app: &mut AppConfig, vault_item_id: &Uuid, apiclient: &mut ApiClient) -> anyhow::Result<DecryptedVaultItem> {
    match apiclient.get_item_by_id(vault_item_id).await {
        Ok(item) => {
            match derive_kek(&app.client_state.auth_state.password, &mut app.client_state.auth_state.shared_secret.to_vec(), &app.client_state.auth_state.salt) {
                Ok(hash) => {
                    log::info!("Successfully decrypted item: {} ({})", item.name, item.id);
                    return Ok(DecryptedVaultItem { id: item.id, name: item.name, content: String::from_utf8(aes_decrypt(aes_decrypt(hash.as_bytes().to_vec(), &app.client_state.auth_state.account_key.ciphertext, &app.client_state.auth_state.account_key.nonce).unwrap(), &item.ciphertext, &item.nonce).unwrap()).unwrap() })
                },
                Err(e) => {
                    log::error!("Error decrypting item {} ({}): {}", item.name, item.id, e);
                    Err(e)
                },
            }
        },
        Err(e) => {
            log::error!("Error fetching item {}: {}", vault_item_id, e);
            Err(e.into())
        },
    }
}

pub async fn update_vault_item(app: &mut AppConfig, vault_item_id: Uuid, name: &str, content: &str, apiclient: &mut ApiClient) -> anyhow::Result<()> {
    let hash = derive_kek(&app.client_state.auth_state.password, &mut app.client_state.auth_state.shared_secret.to_vec(), &mut app.client_state.auth_state.salt.to_vec())?;
    let decrypted_key = aes_decrypt(hash.as_bytes().to_vec(), &app.client_state.auth_state.account_key.ciphertext, &app.client_state.auth_state.account_key.nonce).unwrap();
    let new_vault_item = aes_encrypt(decrypted_key, content.as_bytes().to_vec()).unwrap();
    let updated_item = apiclient.update_item(EditVaultItemRequest { name: name.to_string(), encrypted_item: new_vault_item.ciphertext.to_string(), nonce: new_vault_item.nonce.to_string() }, vault_item_id).await?;
    app.client_state.item_ids.insert(updated_item.name, updated_item.id);
    let _ = app.set_item_ids();
    log::info!("Successfully updated vault item {} ({}", name, vault_item_id);
    Ok(())

}
