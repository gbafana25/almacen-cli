use crate::api::api_client;
pub mod api;
pub mod models;
pub mod storage;
pub mod encryption;

fn main() {
    println!("Hello, world!");

    let apiclient = api_client::ApiClient::new("http://localhost:8000".to_string());
}




