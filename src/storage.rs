use std::{collections::HashMap, sync::Arc};

use redb::{Database, ReadableDatabase, TableDefinition};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::RemoteConfig;

const TABLE: TableDefinition<&str, &str> = TableDefinition::new("app_data");
const BYTETABLE: TableDefinition<&str, Vec<u8>> = TableDefinition::new("raw_app_data");

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct EncryptedItem {
    pub ciphertext: Arc<String>,
    pub nonce: Arc<String>,
}

#[derive(Default, Debug)]
pub struct AuthState {
    pub account_key: EncryptedItem,
    pub salt: Arc<Vec<u8>>,
    pub user_id: Uuid,
    pub user_email: Arc<String>,
    pub device_id: Uuid,
    pub shared_secret: Arc<Vec<u8>>,
    pub jwt: Arc<String>,
    pub password_hash: Arc<String>,
    pub password: Arc<String>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct Vault {
    pub vault_name: String,
    pub vault_id: Uuid,
    pub vault_key: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ItemStore {
    pub item_name: String,
    pub item_id: Uuid,
}

impl From<(String, Uuid)> for ItemStore {
    fn from(value: (String, Uuid)) -> Self {
        Self { item_name: value.0, item_id: value.1 }
    }
}

#[derive(Default, Debug)]
pub struct ClientState {
    pub auth_state: AuthState,
    pub vaults: HashMap<String, Vault>,
    pub vault_ids: Vec<Uuid>,
    pub item_ids: HashMap<String, Uuid>,
    pub remote_configs: HashMap<String, RemoteConfig>,
}

pub struct AppConfig {
    pub db: Database,
    pub client_state: ClientState,
}

impl AuthState {
    pub fn new() -> anyhow::Result<Self> {
        Ok(AuthState { 
            account_key: EncryptedItem { ciphertext: Arc::new(String::from("")), nonce: Arc::new(String::from("")) }, 
            salt: Arc::new(vec![]), 
            user_id: Uuid::new_v4(),
            user_email: Arc::new(String::from("")), 
            device_id: Uuid::new_v4(), 
            shared_secret: Arc::new(vec![]),
            jwt: Arc::new(String::from("")),
            password_hash: Arc::new(String::from("")),
            password: Arc::new(String::from("")),
        })
    }
}

impl ClientState {
    pub fn new() -> anyhow::Result<Self> {
        Ok(ClientState { auth_state: AuthState::new()?, vaults: HashMap::new(), vault_ids: vec![], item_ids: HashMap::new(), remote_configs: HashMap::new() })
    }
}

impl AppConfig {
    pub fn new(db_path: &str) -> anyhow::Result<Self> {
        let db = Database::create(db_path)?;
        Ok(AppConfig { db, client_state: ClientState::new()? })
    }

    pub fn read_value(&self, key: &str) -> anyhow::Result<String> {
        let read_txn = self.db.begin_read()?;
        let table = read_txn.open_table(TABLE)?;
        let val = table.get(key)?.ok_or_else(|| anyhow::anyhow!("missing key"))?;
        Ok(val.value().to_string())
    }

    pub fn write_string_value(&self, key: &str, value: &str) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.insert(key, value)?;
        }
        
        write_txn.commit()?;
        Ok(())
    }

    pub fn write_byte_value(&self, key: &str, value: Vec<u8>) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(BYTETABLE)?;
            table.insert(key, value)?;
        }
        
        write_txn.commit()?;
        Ok(())
    }

    pub fn read_byte_value(&self, key: &str) -> anyhow::Result<Vec<u8>> {
        let read_txn = self.db.begin_read()?;
        let table = read_txn.open_table(BYTETABLE)?;
        let val = table.get(key)?.ok_or_else(|| anyhow::anyhow!("missing key"))?;
        Ok(val.value())
    }

    pub fn get_account_key(&mut self) -> anyhow::Result<()> {
        self.client_state.auth_state.account_key = serde_json::from_str(&self.read_value("account_key")?)?;
        Ok(())
    }

    pub fn set_account_key(&mut self, account_key: EncryptedItem) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.insert("account_key", serde_json::to_string(&account_key)?.as_str())?;
        }
        write_txn.commit()?;
        self.client_state.auth_state.account_key = account_key;
        Ok(())
    }

    pub fn set_jwt_token(&mut self, jwt: &str) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.insert("jwt", jwt)?;
        }
        write_txn.commit()?;
        self.client_state.auth_state.jwt = Arc::from(jwt.to_string());
        Ok(())
    }

    pub fn get_jwt_token(&mut self) -> anyhow::Result<()> {
        self.client_state.auth_state.jwt = Arc::from(self.read_value("jwt")?);
        Ok(())
    }

    pub fn get_salt(&mut self) -> anyhow::Result<()> {
        self.client_state.auth_state.salt = Arc::new(self.read_byte_value("salt")?);
        Ok(())
    }

    pub fn set_salt(&mut self, salt: Vec<u8>) -> anyhow::Result<()> {
        self.write_byte_value("salt", salt)?;
        Ok(())
    }

    pub fn get_user_id(&mut self) -> anyhow::Result<()> {
        self.client_state.auth_state.user_id = Uuid::parse_str(&self.read_value("user_id")?)?;
        Ok(())
    }

    pub fn set_user_id(&self, user_id: Uuid) -> anyhow::Result<()> {
        self.write_string_value("user_id", &user_id.to_string())?;
        Ok(())
    }

    pub fn get_user_email(&mut self) -> anyhow::Result<()> {
        self.client_state.auth_state.user_email = Arc::from(self.read_value("user_email")?);
        Ok(())
    }

    pub fn set_user_email(&mut self, user_email: &str) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.insert("user_email", user_email)?;
        }
        write_txn.commit()?;
        self.client_state.auth_state.user_email = Arc::from(user_email.to_string());
        Ok(())
    }

    pub fn get_device_id(&mut self) -> anyhow::Result<()> {
        self.client_state.auth_state.device_id = Uuid::parse_str(&self.read_value("device_id")?)?;
        Ok(())
    }

    pub fn set_device_id(&self, device_id: Uuid) -> anyhow::Result<()> {
        self.write_string_value("device_id", &device_id.to_string())?;
        Ok(())
    }

    pub fn get_shared_secret(&mut self) -> anyhow::Result<()> {
        self.client_state.auth_state.shared_secret = Arc::new(self.read_byte_value("shared_secret")?);
        Ok(())
    }

    pub fn set_shared_secret(&self, shared_secret: Vec<u8>) -> anyhow::Result<()> {
        self.write_byte_value("shared_secret", shared_secret)?;
        Ok(())
    }

    pub fn get_vault(&mut self, vault_name: &String) -> anyhow::Result<()> {
        self.client_state.vaults.insert(vault_name.to_string(), serde_json::from_str(&self.read_value(&vault_name.to_string())?)?);
        Ok(())
    }

    pub fn set_vault(&self, vault_name: &String, vault: Vault) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.insert(&*vault_name.to_string(), serde_json::to_string(&vault)?.as_str())?;
        }
        write_txn.commit()?;
        Ok(())
    }

    pub fn remove_vault(&mut self, vault_name: &String) -> anyhow::Result<()> {
        self.client_state.vaults.remove(&vault_name.to_string());
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.remove(&*vault_name.to_string())?;
        }
        write_txn.commit()?;
        Ok(())
    }

    pub fn set_password_hash(&mut self, hash: &str) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.insert("password_hash", hash)?;
        }
        write_txn.commit()?;
        self.client_state.auth_state.password_hash = Arc::from(hash.to_string());
        Ok(())
    }

    pub fn get_password_hash(&mut self) -> anyhow::Result<()> {
        self.client_state.auth_state.password_hash = Arc::from(self.read_value("password_hash")?);
        Ok(())
    }

    // construct a vector of ItemStore { item_name, item_id } from the item_ids hashmap used in the client state
    pub fn set_item_ids(&self) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            let item_vector: Vec<ItemStore> = self.client_state.item_ids.clone().into_iter().map(Into::into).collect();
            table.insert("item_ids", serde_json::to_string(&item_vector)?.as_str())?;
        }
        write_txn.commit()?;
        Ok(())
    }

    // repopulate the item_ids hashmap using the vector of ItemStore
    pub fn get_item_ids(&mut self) -> anyhow::Result<()> {
        let item_vector: Vec<ItemStore> = serde_json::from_str(&self.read_value("item_ids")?)?;
        for i in item_vector {
            self.client_state.item_ids.insert(i.item_name, i.item_id);
        }
        Ok(())
    }

    pub fn set_remote_config(&self) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            let config_vector: Vec<RemoteConfig> = self.client_state.remote_configs.clone().into_iter().map(Into::into).collect();
            table.insert("remote_configs", serde_json::to_string(&config_vector)?.as_str())?;
        }
        write_txn.commit()?;
        Ok(())
    }

    pub fn get_remote_configs(&mut self) -> anyhow::Result<()> {
        let config_vector: Vec<RemoteConfig> = serde_json::from_str(&self.read_value("remote_configs")?)?;
        for c in config_vector {
            self.client_state.remote_configs.insert(c.clone().name, c);
        }
        Ok(())
    }

    pub fn set_active_remote(&mut self, active_config_name: String) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.insert("active_config_name", active_config_name.as_str())?;
        }
        write_txn.commit()?;
        Ok(())
    }

    pub fn get_active_remote(&self) -> anyhow::Result<String> {
        Ok(self.read_value("active_config_name")?)
    }
}