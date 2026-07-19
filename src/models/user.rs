use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Debug)]
pub struct LoginResponse {
    pub id: Uuid,
    pub email: String,
    pub jwt: String,
    pub account_key: String,
    pub acct_key_nonce: String,
    pub salt: String,
}

#[derive(Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub account_key: String,
    pub acct_key_nonce: String,
    pub salt: String,
}

#[derive(Serialize, Deserialize)]
pub struct SignupRequest {
    pub email: String,
    pub password: String,
    pub account_key: String,
    pub acct_key_nonce: String,
    pub salt: String,
}