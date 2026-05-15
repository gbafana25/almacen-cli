use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct CreateDeviceRequest {
   pub name: String,
   pub user_id: Uuid,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DeviceResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
}