use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct CreateVaultRequest {
    name: String,
    device_id: Uuid,
    user_id: Uuid,
    encrypted_vault_key: String,
    nonce: String,
}

#[derive(Serialize, Deserialize)]
pub struct VaultResponse {
    id: Uuid,
    name: String,
    created_by_device_id: Uuid,
}