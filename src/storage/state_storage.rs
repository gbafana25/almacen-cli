use std::iter::Map;
use anyhow::Result;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct AccountKey {
    pub ciphertext: String,
    pub nonce: String,
}

pub struct AuthState {
    pub jwt: String,
    pub account_key: AccountKey,
    pub salt: String,
    pub user_id: Uuid,
    pub device_id: Uuid,
    pub shared_secret: String,
}

pub struct ClientState {
    pub auth_state: sled::Tree,
    pub vault_keys: sled::Tree,
    pub vault_names: sled::Tree,
    
}

impl ClientState {
    pub fn new(db: &sled::Db) -> sled::Result<Self> {
        Ok(Self { auth_state: db.open_tree("auth")?, vault_keys: db.open_tree("vault_keys")?, vault_names: db.open_tree("vault_names")? })
    }

    pub fn get_account_key(&self) -> Result<Option<AccountKey>> {
        let value = self.auth_state.get("account_key")?;
        match value {
            Some(v) => {
                Ok(Some(bincode::deseralize(&v)?))
            },
            None => Ok(None),
        }
    }

    pub fn set_account_key(&self, account_key: AccountKey) -> anyhow::Result<()> {
        self.auth_state.insert("account_key", bincode::serialize(&account_key)?)?;
        Ok(())
    }
}