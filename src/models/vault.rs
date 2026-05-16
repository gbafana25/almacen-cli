use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct CreateVaultRequest {
    pub name: String,
    pub device_id: Uuid,
    pub user_id: Uuid,
    pub encrypted_vault_key: String,
    pub nonce: String,
}

#[derive(Serialize, Deserialize)]
pub struct VaultResponse {
    pub id: Uuid,
    pub name: String,
    pub created_by_device_id: Uuid,
}