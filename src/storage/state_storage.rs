use redb::{Database, ReadableDatabase, TableDefinition};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const TABLE: TableDefinition<&str, &str> = TableDefinition::new("app_data");
const BYTETABLE: TableDefinition<&str, Vec<u8>> = TableDefinition::new("raw_app_data");

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct EncryptedItem {
    pub ciphertext: String,
    pub nonce: String,
}

#[derive(Serialize, Deserialize, Default)]
pub struct AuthState {
    pub jwt: String,
    pub account_key: EncryptedItem,
    pub salt: String,
    pub user_id: Uuid,
    pub device_id: Uuid,
    pub shared_secret: String,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Vault {
    pub vault_name: String,
    pub vault_key: String,
}

#[derive(Serialize, Deserialize, Default)]
pub struct VaultState {
    pub vaults: Vec<Vault>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct ClientState {
    pub auth_state: AuthState,
    pub vaults: VaultState,
    
}

pub struct AppConfig {
    pub db: Database,
}

impl AppConfig {
    pub fn new() -> anyhow::Result<Self> {
        let db = Database::create("my_db.redb")?;
        Ok(AppConfig { db })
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

    pub fn get_account_key(&self) -> anyhow::Result<String> {
        Ok(self.read_value("account_key")?)

    }

    pub fn set_account_key(&self, account_key: EncryptedItem) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(TABLE)?;
            table.insert("account_key", serde_json::to_string(&account_key)?.as_str())?;
        }
        write_txn.commit()?;
        Ok(())
    }

    pub fn get_salt(&self) -> anyhow::Result<String> {
        Ok(self.read_value("salt")?)
    }

    pub fn set_salt(&self, salt: Vec<u8>) -> anyhow::Result<()> {
        self.write_byte_value("salt", salt)?;
        Ok(())
    }

    pub fn get_user_id(&self) -> anyhow::Result<Uuid> {
        Ok(Uuid::parse_str(&self.read_value("user_id")?)?)
    }

    pub fn set_user_id(&self, user_id: Uuid) -> anyhow::Result<()> {
        self.write_string_value("user_id", &user_id.to_string())?;
        Ok(())
    }

    pub fn get_device_id(&self) -> anyhow::Result<Uuid> {
        Ok(Uuid::parse_str(&self.read_value("device_id")?)?)
    }

    pub fn set_device_id(&self, device_id: Uuid) -> anyhow::Result<()> {
        self.write_string_value("device_id", &device_id.to_string())?;
        Ok(())
    }

    pub fn get_shared_secret(&self) -> anyhow::Result<Vec<u8>> {
        Ok(self.read_byte_value("shared_secret")?)
    }

    pub fn set_shared_secret(&self, shared_secret: Vec<u8>) -> anyhow::Result<()> {
        self.write_byte_value("shared_secret", shared_secret)?;
        Ok(())
    }

    pub fn get_vault(&self, vault_id: Uuid) -> anyhow::Result<String> {
        Ok(self.read_value(&vault_id.to_string())?)
    }

    pub fn set_vault(&self, vault_id: Uuid, vault: Vault) -> anyhow::Result<()> {
        let write_txn = self.db.begin_write()?;
        let mut table = write_txn.open_table(TABLE)?;
        table.insert(&*vault_id.to_string(), serde_json::to_string(&vault)?.as_str())?;
        Ok(())
    }
}