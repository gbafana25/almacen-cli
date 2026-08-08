use std::sync::Arc;

use aes_gcm::{
    Aes256Gcm, Key, Nonce, aead::{Aead, AeadCore, KeyInit, OsRng} // Or `Aes128Gcm`
};
use argon2::{
    Algorithm, Argon2, Params, Version, password_hash::{
        PasswordHasher, SaltString
    }
};
use rand::prelude::*;
use base64::prelude::*;
use crate::storage::EncryptedItem;
use rand::distr::{Alphanumeric, SampleString}; 

pub fn generate_secret_key() -> Vec<u8> {
    let mut rng: StdRng = rand::make_rng();
    let mut data = vec![0u8; 32];
    rng.fill_bytes(&mut data);
    data
}

pub fn generate_account_key() -> Vec<u8> {
    let mut rng: StdRng = rand::make_rng();
    let mut data = vec![0u8; 32];
    rng.fill_bytes(&mut data);
    data
}

pub fn generate_salt() -> Vec<u8> {
    let mut rng: StdRng = rand::make_rng();
    let mut data = vec![0u8; 16];
    rng.fill_bytes(&mut data);
    data
}

pub fn generate_password() -> String {
    Alphanumeric.sample_string(&mut rand::rng(), 32)
}

pub fn derive_kek(password: &str, secret_key: &mut Vec<u8>, salt: &Vec<u8>) -> anyhow::Result<String> {
    let params = Params::new(
        4096, // memory in KiB
        1,    // iterations
        2,    // parallelism
        Some(32),
    ).unwrap();

    let argon2 = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        params,
    );
    let mut combined_secret = password.as_bytes().to_vec();
    combined_secret.extend_from_slice(secret_key);
    let salt_string = SaltString::encode_b64(salt).unwrap();
    let hash = argon2.hash_password(&combined_secret, &salt_string).unwrap().hash.unwrap();
    Ok(BASE64_STANDARD.encode(hash.as_bytes().to_vec()))
}

pub fn aes_encrypt(key: Vec<u8>, plaintext: Vec<u8>) -> anyhow::Result<EncryptedItem, aes_gcm::Error> {
    let key = Key::<Aes256Gcm>::from_slice(&key[..32]);
    let cipher = Aes256Gcm::new(&key);
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let text = cipher.encrypt(&nonce, plaintext.as_ref());

    match text {
        Ok(t) => Ok(
            EncryptedItem { ciphertext: Arc::new(BASE64_STANDARD.encode(t)), nonce: Arc::new(BASE64_STANDARD.encode(nonce)) }
        ),
        Err(e) => Err(e),
    }
}

pub fn aes_decrypt(key: Vec<u8>, ciphertext: &String, nonce: &String) -> anyhow::Result<Vec<u8>, aes_gcm::Error> {
    let nonce_decoded = BASE64_STANDARD.decode(nonce).unwrap();
    let ciphertext = BASE64_STANDARD.decode(ciphertext).unwrap();
    let key = Key::<Aes256Gcm>::from_slice(&key[..32]);
    let cipher = Aes256Gcm::new(&key);
    let nonceval = Nonce::from_slice(&nonce_decoded);
    let text = cipher.decrypt(&nonceval, ciphertext.as_ref());

    match text {
        Ok(t) => Ok(t),
        Err(e) => Err(e),
    }
}
