use crate::{api::api_client, encryption::encryption_helpers::{aes_encrypt, derive_kek, generate_account_key, generate_salt, generate_secret_key}, models::{device::CreateDeviceRequest, user::{LoginRequest, SignupRequest}}, storage::state_storage::AppConfig};
use base64::prelude::*;

pub mod api;
pub mod models;
pub mod storage;
pub mod encryption;

#[tokio::main]
async fn main() {

    let mut apiclient = api_client::ApiClient::new("http://localhost:8000".to_string()).unwrap();
    
    let app: AppConfig = AppConfig::new().unwrap();

    let password: String = String::from("testpassword");
    let secret_key = generate_secret_key();
    let salt = generate_salt();
    let account_key = generate_account_key();
    

    let _ = app.set_shared_secret(secret_key.clone());
    let _ = app.set_salt(salt.clone());
    match derive_kek(&password, secret_key, salt.clone()) {
        Ok(hash) => {
            println!("{:?}", hash);
            let enc_account_key = aes_encrypt(hash.as_bytes().to_vec(), account_key).unwrap();
            let signup_account_key = enc_account_key.clone();
            let signup_req = SignupRequest { email: String::from("test@email.com"), password: String::from("testpassword"), account_key: signup_account_key.ciphertext, acct_key_nonce: signup_account_key.nonce, salt: BASE64_STANDARD.encode(salt)};
            //let login_req = LoginRequest { id: app.get_user_id().unwrap(), password: String::from("testpassword")};
            
            
            match apiclient.signup(signup_req).await {
                Ok(resp) => {
                    println!("{}", resp.id);
                    let _ = app.set_user_id(resp.id);
                },
                Err(e) => {
                    println!("{}", e)
                }
            }
            
            
            /* 
            match apiclient.login(login_req).await {
                Ok(resp) => {
                    //println!("{}", resp.jwt);
                    let user_id = app.get_user_id().unwrap();
                    let _ = apiclient.create_device(CreateDeviceRequest { name: String::from("device1"), user_id: user_id}).await;
                    let resp = apiclient.get_devices(user_id).await.unwrap();
                    println!("{:?}", resp);
                },
                Err(e) => println!("{}", e),
            }
            */
            

            let _ = app.set_account_key(enc_account_key);
        },
        Err(e) => println!("{}", e),
    }
    
}