use std::sync::Arc;

use base64::prelude::*;

use crate::{api::api_client::ApiClient, encryption::encryption_helpers::{aes_encrypt, derive_kek, generate_account_key, generate_salt, generate_secret_key}, models::{device::CreateDeviceRequest, user::{LoginRequest, SignupRequest}}, storage::state_storage::AppConfig};

// should AppConfig and ApiClient be pointers?
pub async fn signup(mut app: AppConfig, email: &str, password: &str, apiclient: &mut ApiClient) {
    let salt = Arc::new(generate_salt());

    {
        let _ = app.set_shared_secret(generate_secret_key());
        let _ = app.set_salt(salt.to_vec());
        let _ = app.get_shared_secret();
        let _ = app.get_salt();

    }

    match derive_kek(password, &mut app.client_state.auth_state.shared_secret.to_vec(), &app.client_state.auth_state.salt.to_vec()) {
        Ok(hash) => {
            let account_key = generate_account_key();
                let enc_account_key = aes_encrypt(hash.as_bytes().to_vec(), account_key).unwrap();
                let signup_account_key = enc_account_key.clone();
                let signup_req = SignupRequest { email: String::from(email), password: String::from(password), account_key: signup_account_key.ciphertext.to_string(), acct_key_nonce: signup_account_key.nonce.to_string(), salt: BASE64_STANDARD.encode(salt.to_vec())};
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
        },
        Err(e) => println!("{}", e)
    }

}

pub async fn login(app: &mut AppConfig, password: &str, apiclient: &mut ApiClient) {
    let _ = app.get_shared_secret();
    let _ = app.get_salt();
    let _ = app.get_user_id();
    let _ = app.get_account_key();

    match derive_kek(&password, &mut app.client_state.auth_state.shared_secret.to_vec(), &app.client_state.auth_state.salt.to_vec()) {
        Ok(_hash) => {
            let login_req = LoginRequest { id: app.client_state.auth_state.user_id, password: String::from(password)};
                
            match apiclient.login(login_req).await {
                Ok(_resp) => {},
                Err(e) => println!("{}", e)
            }
        },
        Err(e) => println!("{}", e)
    }
}

pub async fn create_device(app: &mut AppConfig, device_name: &str, apiclient: &mut ApiClient) {
    match apiclient.create_device(CreateDeviceRequest { name: String::from(device_name), user_id: app.client_state.auth_state.user_id}).await {
        Ok(_resp) => {
            let resp = apiclient.get_devices(app.client_state.auth_state.user_id).await.unwrap();
            let _ = app.set_device_id(resp.get(0).unwrap().id);
            let _ = app.get_device_id();
        },
        Err(e) => println!("{}", e)
    }

}

pub async fn create_vault(app: &mut AppConfig, apiclient: &mut ApiClient) {
    
}