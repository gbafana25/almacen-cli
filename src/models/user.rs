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
    pub id: Uuid,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct UserResponse {
    id: Uuid,
    email: String,
    account_key: String,
    acct_key_nonce: String,
    salt: String,
}

#[derive(Serialize, Deserialize)]
pub struct SignupRequest {
    email: String,
    password: String,
    account_key: String,
    acct_key_nonce: String,
    salt: String,
}