use crate::{encryption::encryption_helpers::{aes_encrypt, derive_kek, generate_account_key, generate_salt, generate_secret_key}, storage::state_storage::AppConfig};

pub mod api;
pub mod models;
pub mod storage;
pub mod encryption;

fn main() {

    //let apiclient = api_client::ApiClient::new("http://localhost:8000".to_string());
    let app: AppConfig = AppConfig::new().unwrap();
    
    let password: String = String::from("testpassword");
    let secret_key = generate_secret_key();
    let salt = generate_salt();
    let account_key = generate_account_key();

    let _ = app.set_shared_secret(secret_key.clone());
    let _ = app.set_salt(salt.clone());
    match derive_kek(&password, secret_key, salt) {
        Ok(hash) => {
            println!("{:?}", hash);
            let enc_account_key = aes_encrypt(hash.as_bytes().to_vec(), account_key).unwrap();
            
            let _ = app.set_account_key(enc_account_key);
        },
        Err(e) => println!("{}", e),
    }
    
}