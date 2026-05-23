use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct CreateVaultItemRequest {
    pub name: String,
    pub vault_id: Uuid,
    pub encrypted_item: String,
    pub nonce: String,
}

#[derive(Serialize, Deserialize)]
pub struct EditVaultItemRequest {
    pub name: String,
    pub encrypted_item: String,
    pub nonce: String,
}

#[derive(Serialize, Deserialize)]
pub struct VaultItemResponse {
    pub id: Uuid,
    pub name: String,
    pub vault_id: Uuid,
    pub ciphertext: String,
    pub nonce: String,
}