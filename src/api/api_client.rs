use std::{time::Duration};

use reqwest::{Client, header::AUTHORIZATION};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::{device::{CreateDeviceRequest, DeviceResponse}, user::{LoginRequest, LoginResponse, SignupRequest, UserResponse}, vault::{CreateVaultRequest, EditVaultRequest, VaultResponse}, vault_item::{CreateVaultItemRequest, EditVaultItemRequest, VaultItemResponse}};

#[derive(Serialize, Deserialize, Clone)]
pub struct RemoteConfig {
    pub name: String,
    pub base_url: String,
    pub jwt: String,
}

impl From<(String, String)> for RemoteConfig {
    fn from(value: (String, String)) -> Self {
        Self { name: value.0, base_url: value.1, jwt: String::from("") }
    }
}

pub struct ApiClient {
    client: Client,
    pub remote_config: RemoteConfig // always stores the current remote session, other active sessions are stored in redb
}

impl ApiClient {
    pub fn new(base_url: String, port: String, remote_name: String, jwt: Option<String>) -> Result<Self, reqwest::Error> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(10)
            .build()?;

        let url = format!("http://{}:{}", base_url, port);

        Ok(Self { client, remote_config: RemoteConfig { base_url: url, name: remote_name, jwt: jwt.unwrap_or("no jwt".to_string()) } })
    }

    pub async fn set_current_remote(&mut self, config: RemoteConfig, id: Uuid, password: &String) -> Result<LoginResponse, reqwest::Error> {
        self.remote_config = config;
        println!("Config set, attempting to login...");
        match self.login(LoginRequest { id: id, password: password.to_string() }).await {
            Ok(resp_body) => {
                self.remote_config.jwt = resp_body.jwt.clone();
                Ok(resp_body)
            },
            Err(e) => Err(e),
        }
    }

    pub async fn login(&mut self, login_request: LoginRequest) -> Result<LoginResponse, reqwest::Error> {
        let url = format!("{}/login", self.remote_config.base_url);

        let response = self.client
            .post(&url)
            .json(&login_request)
            .send()
            .await?;

        match response.json::<LoginResponse>().await {
            Ok(resp_body) => {
                self.remote_config.jwt = resp_body.jwt.clone();
                Ok(resp_body)
            },
            Err(e) => Err(e),
        }
    }

    pub async fn signup(&self, signup_request: SignupRequest) -> Result<UserResponse, reqwest::Error> {
        let url = format!("{}/signup", self.remote_config.base_url);

        let response = self.client
            .post(&url)
            .json(&signup_request)
            .send()
            .await?;

        response.json::<UserResponse>().await
    }

    pub async fn create_device(&self, device_request: CreateDeviceRequest) -> Result<DeviceResponse, reqwest::Error> {
        let url = format!("{}/create-device", self.remote_config.base_url);

        let response = self.client
            .post(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .json(&device_request)
            .send()
            .await?;

        response.json::<DeviceResponse>().await
    }

    pub async fn get_devices(&self) -> Result<Vec<DeviceResponse>, reqwest::Error> {
        let url = format!("{}/devices", self.remote_config.base_url);

        let response = self.client
            .get(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .send()
            .await?;

        response.json::<Vec<DeviceResponse>>().await
        
    }

    pub async fn create_vault(&self, vault_request: CreateVaultRequest) -> Result<VaultResponse, reqwest::Error> {
        let url = format!("{}/vaults", self.remote_config.base_url);

        let response = self.client
            .post(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .json(&vault_request)
            .send()
            .await?;

        response.json::<VaultResponse>().await
    }

    pub async fn get_vaults(&self) -> Result<Vec<VaultResponse>, reqwest::Error> {
        let url = format!("{}/vaults", self.remote_config.base_url);

        let response = self.client
            .get(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .send()
            .await?;

        response.json::<Vec<VaultResponse>>().await
    }

    pub async fn get_vault_by_id(&self, vault_id: &Uuid) -> Result<VaultResponse, reqwest::Error> {
        let url = format!("{}/vaults/{}", self.remote_config.base_url, vault_id);

        let response = self.client
            .get(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .send()
            .await?;

        response.json::<VaultResponse>().await
    }

    pub async fn update_vault(&self, vault_request: EditVaultRequest, vault_id: &Uuid) -> Result<VaultResponse, reqwest::Error> {
        let url = format!("{}/vaults/{}", self.remote_config.base_url, vault_id);

        let response = self.client
            .put(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .json(&vault_request)
            .send()
            .await?;

        response.json::<VaultResponse>().await
    }

    pub async fn create_item(&self, vault_item_request: CreateVaultItemRequest) -> Result<VaultItemResponse, reqwest::Error> {
        let url = format!("{}/vault-items", self.remote_config.base_url);

        let response = self.client
            .post(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .json(&vault_item_request)
            .send()
            .await?;

        response.json::<VaultItemResponse>().await
    }

    pub async fn get_items(&self, vault_id: Uuid) -> Result<Vec<VaultItemResponse>, reqwest::Error> {
        let url = format!("{}/vault-items/vault/{}", self.remote_config.base_url, vault_id);

        let response = self.client
            .get(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .send()
            .await?;

        response.json::<Vec<VaultItemResponse>>().await

    }

    pub async fn get_item_by_id(&self, vault_item_id: &Uuid) -> Result<VaultItemResponse, reqwest::Error> {
        let url = format!("{}/vault-items/item/{}", self.remote_config.base_url, vault_item_id);

        let response = self.client
            .get(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .send()
            .await?;

        response.json::<VaultItemResponse>().await
    }

    pub async fn update_item(&self, vault_item_request: EditVaultItemRequest, vault_item_id: Uuid) -> Result<VaultItemResponse, reqwest::Error> {
        let url = format!("{}/vault-items/{}", self.remote_config.base_url, vault_item_id);

        let response = self.client
            .put(&url)
            .header(AUTHORIZATION, &self.remote_config.jwt)
            .json(&vault_item_request)
            .send()
            .await?;

        response.json::<VaultItemResponse>().await
    }
}