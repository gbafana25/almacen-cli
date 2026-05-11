use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct CreateDeviceRequest {
   name: String,
   identity_public_key: String,
   user_id: Uuid,
}

#[derive(Serialize, Deserialize)]
pub struct DeviceResponse {
    id: Uuid,
    user_id: Uuid,
    name: String,
    identity_public_key: String,
}